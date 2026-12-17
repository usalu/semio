# Progress and Speed Review, 2026-12-15

## Progress
| Area | State |
|---|---|
| Norm TypeScript tests (70 files, incl. 10 sqlite snapshot suites / 410 tests) | green |
| Crate splits for the source boundary (flow, en1998, iso16757, din16798, vdi3805, journeys) | `cargo check --tests` green |
| Release acceptance `accept-release-norms` | **run 20 in progress**; runs 8–19 failed, every time on infrastructure, never on norm code |
| Kernel, facade and actor libraries | compile; their test targets lack dev-dependencies; actor tests 15/16 |
| en1990 / en1991 cargo test runs, en1992 through vdi3805 sweep | not run (memory was held for release runs) |

## Expected Finish
- **Release run 20:** about 2 h (1.5 h of graph planning, then build and 60 routes). If green, it gives the end-to-end evidence.
- **Then:**
  - fix the test dev-dependencies and the one actor test: about 1 h;
  - en1990 and en1991 runs: about 1–2 h;
  - sweep of the remaining norms: 2–4 h, one cargo job at a time.
- **Realistic total if no new infrastructure breakage:** 6–9 h.
- **Risk:** each of the last 12 release runs hit a new, different blocker.

## Release Run History and Fixes
| Run | Blocker | Fix |
|---|---|---|
| 8 | `semio-os-flow-host-session` over 256 KiB | flow crate split |
| 9–11 | host memory: the `fseventsd` leak grew to 11 GB | user ran `sudo killall fseventsd`; churn fixes in the CAS ledger and closure graph |
| 12–13 | puzzle-wasm units refused after 120 s while siblings held memory | wasm build retries on tempfail; queue timeout now counts from the last progress |
| 14 | admission protocol digest in `Cargo.toml` did not match the schema | digest updated (the existing test would have caught it) |
| 15 | my error: `SEMIO_REPO_SEAL=promote` only promotes, then exits 0 | rerun without it |
| 16 | nested `repo cargo` asked the machine for a new grant | nested commands inherit the parent grant |
| 17–18 | peer edits half-written; duplicated block in `tempfail/🟦️.ts` | waited, removed the duplicate |
| 19 | the 05:28–05:52 lost-update event reverted about 180 files; lost symbols | 113 files restored by audit; 4 symbols reconstructed; `repo` reinstalled |

## Resource Use (Honest)
- **Not saturated.** The binding constraint is one 16 GB machine with a 3.3 GB floor:
  - a release run holds about 2.3 GB, and each cargo job about 2.1 GB;
  - running cargo next to a release run made run 11 fail, so heavy jobs are serialized on purpose.
- **The fleet can't absorb the load:** it answers HTTP 401, so remote execution and the shared CAS are unavailable.
- **Agents:**
  - Sonnet agents were used for every multi-file fix;
  - light bun tests ran in parallel;
  - Haiku was not used, because the audits needed careful judgement.
- **Idle time:** spent mostly in 1.5 h graph planning per release run, which cannot be parallelized on this host.

## Long-Term Speed Improvements (Clean Solutions)
1. **Make shared-tree writes conflict-safe.**
   - Today's lost update reverted about 180 files and destroyed the work of several agents.
   - Writes should be compare-and-swap against the content hash the writer read: the replica refuses stale-base writes instead of last-writer-wins.
   - Keep a per-file version journal so any revert can be undone mechanically.
2. **Fix fleet authentication (HTTP 401).** This single fix would move heavy builds off a 16 GB laptop and remove most memory failures.
3. **Cache graph planning.** 60–90 minutes per release run dominates iteration; key the plan on the manifest digest and re-plan only the affected subgraph.
4. **Run a staged fast check before a release run.** A 10-minute `repo preflight --release` would:
   - check every crate library in the release closure;
   - check source-boundary percentages, protocol digests and dangling imports.
   Six of the 12 failed runs would have been caught in minutes instead of hours.
5. **Unify capacity accounting.**
   - Every nested command inherits its parent grant, by design and in Rust.
   - Refusals name the foreign consumers.
   - `repo doctor` flags fseventsd over 2 GB.
6. **Report what is wrong without digging.**
   - `repo test-file` prints the failing step;
   - release failures print the first real error, not 300k lines of warnings;
   - leftover `DBG wake` prints should be removed from the capacity code.
7. **One source-boundary rule.** `repo limits` should use the admission algorithm (it counts `include_str!`) and warn at 95%.
8. **Regenerated fixtures.** Census counts and twin files come from one generator command, so concurrent edits cannot leave them stale.
