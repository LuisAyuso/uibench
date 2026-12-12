Implement the app described in `/home/luis/code/uibench/SPEC.md` with the
Rust UI framework **{FW}**, as a cargo project in
`/home/luis/code/uibench/apps/{DIR}/` (binary name `uibench-{DIR}`).

Framework, exactly this one (do not substitute a similarly named crate):
{FW_NOTES}

Rules:
- Work only inside `apps/{DIR}/`. Do not read or copy from other directories
  under `apps/`; they are other frameworks' entries in the same comparison.
- Follow the spec's Rules section: the framework's own widgets, its
  recommended state structure, defaults, no performance tricks. Write the
  code the way the framework's docs teach it.
- You may read the framework's docs (docs.rs, its book), its examples and
  its sources under `~/.cargo/registry/src/`.
- Keep comments to a minimum.

Done means:
1. `cargo build --release` passes without warnings you introduced.
2. `/home/luis/code/uibench/run-headless.sh apps/{DIR}` runs the bench mode
   in a headless compositor, exits 0, prints all six `UIBENCH` phase lines,
   and leaves screenshots in `apps/{DIR}/shots/`. Look at the screenshots
   and fix what doesn't match the spec.
3. `apps/{DIR}/NOTES.md` lists, briefly: widgets you had to build yourself,
   spec points you could not meet and why, anything the framework made hard.

Reply with a short summary: what you built, what's in NOTES.md, and whether
the screenshots match the spec.
