ready to land: JH2a (/Users/ueli/semio-wave-sp/1204/JH2/a/stage, 18 files, after JH1,D1,MM1b,N3c,MM1c-a2) and JH2b (/Users/ueli/semio-wave-sp/1204/JH2/b/stage, 20 files, after JH2a,MM1a,A1d,N2d,H445A0i,MM1c-a2,MM1d2); precheck OK for both. Rust edits (4 files) are parse-checked only: the workspace does not build (see Not proven).

# JH2 (12/05): job handles stage 2, stage 3 and the JH1 gaps

## JH2a (stage 2 plus the JH1 gaps)
- MCP tools job_start, job_status, job_attach, job_cancel, job_list come from the same policy asset as the CLI (16 golden vectors). The JH1 catalog `job` op is now covered, so the Rust MCP server no longer has an uncovered op once JH1 lands: land JH2a right after JH1.
- Hint writers: the first-diagnostic step writes compile / test-scenario hints; the owned-execution death note writes the warden hint (action, reason, alarm); the gate writes preemption and lease-loss (ledger custody lost) hints. First hint wins (`cause.json`, link-based), a missing run folder is ignored.
- JH1 gap output: the detached supervisor now pipes the child into a bounded rotating log (segment 16 MiB, bound from policy) and keeps the first actionable diagnostic apart in `first-diagnostic.json`; attach reports skipped bytes (en/de). Before: unbounded `output.log`, first error lost in the noise. After: test with 3000 noise lines (> 80 KiB streamed) holds <= 16 KiB, first E0277 kept with file, line, column, context.
- JH1 gap signal: SIGTERM/SIGINT/SIGQUIT to the supervisor settles the job with cause `signal` naming the signal and stops the child tree. Before: state `lost` / heartbeat-lost. After: finished, receipt cause signal, detail SIGTERM (real detached supervisor, process tree gone). SIGKILL stays heartbeat-lost by design.
- Native child phases: `runOwnedCommand` relays driver/Cargo/link/stage children to `children/<pid>.json` of the parent job; status shows label, phase and age, silent children drop out after 30 s.
- Startup law: row `job-entry` measured 21 modules / 122,634 bytes, no forbidden group; budget 26 / 150,000.
- Tests (independent oracle): MCP/CLI parity of every job vector against raw run files (3 tests), owner of hints (Python brute-force oracle, 91 cases, 0 mismatches), signal cause (cross-process), native child relay and warden hint (owned-execution), D1 step hint, gate preemption hint, CLI first-diagnostic status line.

## JH2b (stage 3)
- Capacity status: each grant carries `agent` and `job` (schema Grant, session type, gate grant creation, library hostSession, lend copy, TS and Rust status render, en/de `owner` messages, report.json fixture). Test: status lines show `(agent planner, job <id>)` / `(Agent planner, Auftrag <id>)`, JSON carries both, untagged grants stay untagged; gate test reads the tags from the ledger file.
- Scheduler: `JobRequest.job` -> job row -> snapshot row (TS reducer, Rust store, Rust snapshot, schema), `scheduler run` passes the run id from `SEMIO_RUN_DIRECTORY`; native-status fixture and test carry the job.

## Proof
- Direct bun tests (nice 15) on live + JH1 + D1 + N4: job suite 20, cross-process 7, CLI parity 3, step 2, owned-execution 2, gate 37 (36 pass, 1 skip), hold-and-wait 4, capacity status 3 (2 native skipped), scheduler 35 + native-status 1, MCP oracle with all job vectors. Stage-restricted tsc: 0 errors (A and B, 22 files).
- Stage was then rebased onto the queued trees it shares files with (MM1b gate, MM1a decision and schema, A1d, N2d, N3c, H445A0i); merges clean, bases recorded.

## Not proven
- Rust: `cargo test -p semio-framework-repo-mcp` and `-p semio-framework-repo-cli` stop in `semio-framework-pack-json` (unresolved `semio_framework_pack_json_core`), also in the live tree: not this lane. The four Rust edits parse (rustfmt) and mirror the TS behaviour; the native status and scheduler tests are skipped here.
- After rebasing onto the MM1/A1/N2 chain the overlay itself is inconsistent (missing `claimLaneCollectionV1`, MM1b typed-wait catalog), so the stacked variants were not re-run end to end; gate 36/36 passed there, status and hold-and-wait could not.
- The lease-loss hint has a pure oracle test only (no gate test that loses custody).
- Gate, contract, decision and schema were rebased onto MM1c-a2's tree (coordinator request); the rebase was textual (scripted edits on that tree) and not re-run end to end. HR2b (decision hunk conflict in precheck, being restaged as HR2b2) must stack on JH2b or be rebased over it.
- Reservation ticket in the job beat: not added.

## Overlay
Deleted at the end. Coordinator warning handled: the overlay held `🌎️hub` and `.🧬semio` as links into live; no write went through them (live files equal their recorded bases); both replaced by real directories.
