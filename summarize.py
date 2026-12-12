import csv, glob, json, os, re, statistics, subprocess

ROOT = os.path.dirname(os.path.abspath(__file__))
PHASES = [("load", 0, 2.5), ("live", 2.5, 8), ("filter", 8, 10), ("drawer", 10, 14), ("idle", 14, 20)]
MANGO_START, MANGO_END = 1.0, 19.0  # autostart_log=1, log_duration=18


def code_size(fw):
    lines = size = 0
    for p in glob.glob(f"{ROOT}/apps/{fw}/**/*", recursive=True):
        if "/target/" in p or not p.endswith((".rs", ".slint")):
            continue
        text = open(p).read()
        size += len(text.encode())
        lines += sum(1 for l in text.splitlines() if l.strip() and not l.strip().startswith("//"))
    return lines, size


def build_info(fw):
    app = f"{ROOT}/apps/{fw}"
    deps = subprocess.run(["cargo", "tree", "--prefix", "none", "-e", "normal"], cwd=app,
                          capture_output=True, text=True).stdout
    bin_ = f"{app}/target/release/uibench-{fw}"
    stripped = f"{ROOT}/results/runs/{fw}.stripped"
    subprocess.run(["strip", "-o", stripped, bin_])
    return len({l.split(" (")[0] for l in deps.splitlines() if l.strip()}), os.path.getsize(stripped) / 2**20


def run_metrics(d):
    samples = [(float(r["t"]), float(r["cpu_s"]), int(r["rss_kb"])) for r in csv.DictReader(open(f"{d}/samples.csv"))]
    frames = []
    for f in glob.glob(f"{d}/uibench-*.csv"):
        if f.endswith("_summary.csv"):
            continue
        rows = list(csv.reader(open(f)))[3:]
        frames = [(MANGO_START + int(r[-1]) / 1e9, float(r[1])) for r in rows if len(r) > 2]
    out = {}
    for name, a, b in PHASES:
        s = [x for x in samples if a <= x[0] < b]
        ft = sorted(t for (tt, t) in frames if a <= tt < b)
        span = (s[-1][0] - s[0][0]) if len(s) > 1 else 0
        out[name] = {
            "cpu_ms_per_s": (s[-1][1] - s[0][1]) / span * 1000 if span else None,
            "rss_mb": max(x[2] for x in s) / 1024 if s else None,
            "fps": len(ft) / (min(b, MANGO_END) - max(a, MANGO_START)) if frames else None,
            "frame_p50_ms": ft[len(ft) // 2] if ft else None,
            "frame_p99_ms": ft[min(len(ft) - 1, int(len(ft) * 0.99))] if ft else None,
        }
    return out


def med(vals):
    vals = [v for v in vals if v is not None]
    return statistics.median(vals) if vals else None


summary = {}
for fw in sorted(os.listdir(f"{ROOT}/results/runs")):
    runs = sorted(glob.glob(f"{ROOT}/results/runs/{fw}/*/samples.csv"))
    if not runs:
        continue
    per_run = [run_metrics(os.path.dirname(r)) for r in runs]
    loc, size = code_size(fw)
    deps, mb = build_info(fw)
    summary[fw] = {
        "loc": loc, "source_kb": size / 1024, "deps": deps, "binary_mb": mb, "runs": len(runs),
        "phases": {p: {k: med([r[p][k] for r in per_run]) for k in per_run[0][p]} for p, _, _ in PHASES},
    }
json.dump(summary, open(f"{ROOT}/results/summary.json", "w"), indent=1)

fmt = lambda v, d=1: "–" if v is None else f"{v:.{d}f}"
print("| | LOC | source KB | crates | binary MB |\n|---|---|---|---|---|")
for fw, s in summary.items():
    print(f"| {fw} | {s['loc']} | {fmt(s['source_kb'])} | {s['deps']} | {fmt(s['binary_mb'])} |")
for key, label, d in [("cpu_ms_per_s", "CPU ms per s", 0), ("rss_mb", "peak RSS MB", 0), ("fps", "frames per s", 0),
                      ("frame_p50_ms", "frame time p50 ms", 1), ("frame_p99_ms", "frame time p99 ms", 1)]:
    print(f"\n{label}\n\n| | " + " | ".join(p for p, _, _ in PHASES) + " |\n" + "|---" * (len(PHASES) + 1) + "|")
    for fw, s in summary.items():
        print(f"| {fw} | " + " | ".join(fmt(s["phases"][p][key], d) for p, _, _ in PHASES) + " |")
