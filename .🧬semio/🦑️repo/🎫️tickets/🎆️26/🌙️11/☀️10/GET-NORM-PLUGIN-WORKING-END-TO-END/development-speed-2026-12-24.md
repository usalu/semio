# How to make development faster: findings from the norm nights (24 Dec 2026, 03:30)

Measured on this machine (16 GB, 10 cores). Ordered by effect. "Seen" is what happened, "Fix" the clean solution.

## 1. A type check for every session, before any test run
- Seen: compile errors ended runs after 20 to 50 minutes. `norm-typecheck.sh` (rustc metadata against saved libraries, 1 to 3 minutes, about 1 GB peak) checked 14 of 15 norms completely in half an hour and it found 4 errors on the way (DIN 4108 two, EN 1992 one, EN 1998 one); ISO 16757 has 5 targets it could not check.
- Fix: make it a repo command (`repo check <project>`), for every Rust project, on the libraries of the last green build, run automatically when a session says it is done.

## 2. A stable, green base for everybody
- Seen: live has not compiled since at least 23 Dec, because half-finished reworks of several machines arrive file by file. We needed a frozen copy, a shield for about 60 foreign files and an allow-list.
- Fix: large changes arrive as one closed set (all files or none), only after the type check; the last green state is always available as a named read-only base. This keeps the one shared worktree and needs no branches.

## 3. Memory
- Seen: 5 to 7 GB go to services: fseventsd 5.7 GB (grows while many files change), replica 2.4 to 3.6 GB, one MCP server per session (reserves 750 MB, uses 250 MB). A norm run waited 17 minutes for 1.7 GB.
- Fix: one shared MCP server per machine; services book what they use; replica with bounded memory; build folders, caches and generated files outside the watched tree (or excluded from FSEvents), so that fseventsd stays small. A 64 GB build machine would allow 6 to 8 runs side by side.

## 4. Smaller crates and stable interfaces
- Seen: a change in shared code rebuilds all 15 norms; one correction in the core of EN 1998 rebuilt 119 packages; text mutation units need 3 GB each.
- Fix: thin contract crates (types only) below the norms, checks and drawings above them; generated mutation texts as data instead of code; a budget per unit (1.5 GB, 60 s) enforced by a test.

## 5. Tests: select, share, stop early
- Seen: the run of EN 1998 took 54 minutes with syncing and waiting, almost all of it building; its slowest test group took 83 s. The editor, viewer and examples ran only at the very end. Eleven norms had no small test that a 3D view is refused.
- Fix: run only tests whose inputs changed; one shared law suite for all norms (scene valid, no refusal note, decimal sign, no internal names, both axes, offered remedies clear the check) instead of 15 hand-written copies; time limit per test.

- Seen (24 Dec 07:05): 577 generated mutation crates of the 15 norms hold no test (EN 1998: 83 of 84 ran none), but `cargo test --all-targets` built a test program of about 3 GB for each; in EN 1993 this alone would have taken about an hour.
- Fix: `[lib] test = false` (and `doctest = false`) in every generated leaf crate, written by its generator, and a repo check that names crates whose test build runs no test.

## 6. The same knowledge once
- Seen: the same faults were found norm by norm: assumed buckling length, untested remedies, one axis only, raw names, decimal point in German.
- Fix: put them into shared building blocks that make the fault impossible (a length type that knows whether it was entered; a remedy that only exists after a passing check; numbers and choices that can only be written per language), plus a rule list that every new session reads first.

## 7. Work of the agents
- Seen: 15 sessions at once compete for one build; nine tasks sent out together blocked the queue for 17 minutes (my fault).
- Fix: many readers, few builders: at most two type checks and one run per machine, priority for runs, a queue with bookings, automatic reports only on change. Golden files are reviewed as a readable difference, not as bytes.

## 8. Disk
- Seen: 9 identical 430 MB copies of the MCP server (3.9 GB); build images never return freed blocks (6 GB now); logs of 10 MB per run.
- Fix: one content-addressed copy or a filesystem clone; images that are trimmed after each run; compressed logs.

## 9. The fleet
- Seen: remote compiling exists, but reads versions that do not match and small units are slower than local; in practice this machine did most of the work.
- Fix: identical, pinned toolchain and base on every machine; whole norms per machine instead of single units (15 norms on 5 machines: three rounds instead of fifteen).

## Order
1, 7 and 8 are small and pay off at once; 2, 3 and 9 bring most for all projects; 4, 5 and 6 are the lasting rebuild. Nothing here is started; it needs a decision of the dev, except the MCP copies (being fixed).

## Found on 24 December, 09:10 to 09:30

1. **Every `repo` start asks the shared store without a time limit** (`🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🦀️.rs`, line 183: `is_file()` on the NFS folder, mounted `hard`). When the server went away at about 09:12, all commands of all sessions hung in the kernel. Proposal: ask the store only in a helper thread with a limit of some 100 ms, or only when the server's port answers; mount `soft,intr`.
2. **Plain cargo is more than ten times faster than `repo cargo` for the same frozen sources:** 282 crates in 2:15 minutes with 3 jobs, against 90 crates in 12 minutes (wrapper, broker, one unit at a time, bookings). Proposal: book once per run, let cargo's own job server work inside it, keep the unit store for whole runs instead of single units.
3. **6,144 MB for every final wasm unit is a guess that blocks everybody:** measured 345 MB. Proposal: take the measured peak of the last run, start unknown units with 1,500 MB.
4. A request that cannot be met keeps its first place in the queue and stops all smaller ones behind it. Proposal: let smaller requests pass.
