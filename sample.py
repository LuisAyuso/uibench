import os, sys, time
pid, out = sys.argv[1], sys.argv[2]
tck = os.sysconf("SC_CLK_TCK")
t0 = time.monotonic()
with open(out, "w") as f:
    f.write("t,cpu_s,rss_kb\n")
    while True:
        try:
            stat = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
            rss = next(l for l in open(f"/proc/{pid}/status") if l.startswith("VmRSS")).split()[1]
        except (FileNotFoundError, ProcessLookupError, StopIteration):
            break
        f.write(f"{time.monotonic() - t0:.3f},{(int(stat[11]) + int(stat[12])) / tck:.3f},{rss}\n")
        time.sleep(0.05)
