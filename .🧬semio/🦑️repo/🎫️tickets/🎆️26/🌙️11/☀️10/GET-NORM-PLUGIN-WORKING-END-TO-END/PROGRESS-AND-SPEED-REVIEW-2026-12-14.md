# Progress and Speed Review, 2026-12-14

## Progress
| Area | State |
|---|---|
| Norm TypeScript tests (70 files) | green; this includes the 10 sqlite snapshot suites (410 tests) |
| `repo` self-install | green (install 9, launcher 1.1.0) |
| Release acceptance `accept-release-norms` | run 8: 21 of 22 steps green, last step failed on a source boundary (now fixed); runs 9–11 never started (memory) |
| Crate source-boundary splits (flow, capacity-decision, replica, en1998, iso16757, din16798, vdi3805, journey driver) | written, **not compiled** |
| en1990 / en1991 Rust fixes | written; en1990 was at 351/6/1 (passed/failed/ignored) before the last fixes; not re-run |
| en1992 through vdi3805 cargo sweep | not run |

## Expected Finish
I can't give a date: every remaining step needs cargo or the release run, and the host is below the capacity floor (2.8 GB available, 3.3 GB floor). Once you have run `sudo killall fseventsd` or rebooted, I expect:
1. compiling the splits and fixing fallout: 1–2 h;
2. release run 11: about 60 min of graph planning plus the build and the 60 routes, about 2 h;
3. en1990, en1991 and the rest of the sweep: 2–4 h, overlapping with the release run when memory allows two cargo jobs.

A 12-hour watcher is armed. It starts release run 11 automatically once 5.7 GB is available.

## Problems Faced and Fixed
- **Source-boundary breaches** (256 KiB, 32 files, 4000 lines per crate) failed three release runs: decl-app, capacity-decision and flow-host-session. Fixed by docstring trimming and crate splits; an audit of all 5281 crates then split 5 more over or near the limit.
- **`repo` self-reinstall broken by stale working-tree files:** older Dec 8–11 copies of callees didn't match their current callers. Fixed by restoring the specific files from HEAD (about 10 files).
- **en1998 TypeScript twin drift:** fixed by regenerating the twins scoped to the whole artifact. Scoping to the mutations folder can't resolve references into the artifact's other schemas.
- **insert-bindings feature:** the test's default-row seeder didn't understand the closed-choice `pattern`s; fixed.
- **en1990 reason rules (EN and DE), catalogue fixture, mutation coverage (30 → 134 kinds), UI arena admission, schema-close effect:** written; verification is pending.
- **Not fixable from my side:**
  - `fseventsd` leak (4 → 11 GB): needs root;
  - fleet scheduler returns HTTP 401: credentials or service owner.

## Resource Use (Honest)
I am **not** saturating the machine, and I can't. Every heavy job is refused by the capacity gate. Running more agents would add file churn, and with it fseventsd growth, without being able to compile anything. Only small bun runs (512 MB, light lane) are admitted; I used those for all TypeScript verification. CPU is mostly idle; memory is the single bottleneck.

## Long-Term Speed Improvements (Clean Solutions)
1. **Make source snapshots free of FSEvents churn.**
   - Each `repo test-file` / `run` currently materialises a 189k-file snapshot, which is a prime suspect for the fseventsd blow-up.
   - Use APFS clonefile of a single directory, or a content-addressed read-only overlay, placed on a volume with `.fseventsd/no_log`.
   - Reuse the snapshot when the source digest is unchanged.
2. **One boundary rule, checked at edit time.**
   - Make `repo limits` use the admission module itself (including `include_str!` content) and report percent per crate.
   - Fail the edit-health check at ≥ 95%, so splits happen before a release run, not after a 60-minute plan.
3. **Cache graph planning.** 60 minutes of planning per release run dominates iteration. Key the plan by the source digest of the manifests and reuse it; re-plan only the affected subgraph.
4. **Fleet authentication health check.** Have `repo doctor` detect the 401 and repair or report the credentials, so heavy builds offload instead of competing for a 16 GB laptop.
5. **The capacity gate should name foreign memory.**
   - When it refuses, print the top foreign consumers, including the compressor and fseventsd.
   - Let `repo doctor` warn early when fseventsd is over 2 GB, together with the one remediation step.
6. **Detect stale working-tree files.** Add a `repo doctor` check that lists tracked files whose content is older than callers depending on them, in other words whose mtime is older than HEAD while they differ from it, and offers a per-file restore. This would have saved several install cycles.
7. **The test runner reports the failing step.** `repo test-file` should print the failing assertion or scenario; today it prints only "1 fail", which forced an agent investigation.
8. **Generate the census and count fixtures** (insert rules, mutation kinds, fixture counts) from the Rust source with one command, instead of hand-maintained numbers.
9. **Scope schema-twin generation automatically to the reference closure** when `--under` points at a subfolder, instead of emitting nothing.
