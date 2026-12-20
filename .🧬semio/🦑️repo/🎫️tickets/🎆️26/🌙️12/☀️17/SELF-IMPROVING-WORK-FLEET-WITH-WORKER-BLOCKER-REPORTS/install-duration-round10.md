# Install duration and the SIGTERM of run 20261220T081532613Z-46047-tkb03w (round 10)

## 1. Who sent the SIGTERM (10:11:19, exit 143)

Evidence, all read-only:

- Run record: started 09:15:32, ended 10:11:21 (3348 s), `signal: 15`, state `cancelled`; tail `SIGTERM received ... Cancelled (SIGTERM) ... build:neutral-child was cancelled`.
- Kill journal `~/Library/Caches/semio/host-capacity/stop-requests`: 68 records between 10:10:50 and 10:11:22, all written by the install's own tree (pids 56416, 56707, 56961, 57166, 57258) after it was cancelled (`cancelled`, `owned termination of a verified process/group`). No record targets pid 46047 or its group, and none exists before 10:11:19.4.
- Memory warden (`warden/alarms.jsonl`, `warden/cancelled`): last action 09:37:32 (cancel of a ticket script, pid 10583); nothing at 10:11. The warden writes a cancel record before it signals, and the install's own `attributedTerminationV1` would have printed it.
- Heal watcher: its install runs under `timeout -s KILL` (SIGKILL, never SIGTERM) and is a normal caller of the flight; no code of the flight, the lease, the watchdog (it exits 124 itself) or the heal sends a signal to a holder (`✈️flight/🦀️.rs` has no kill path; waiters only wait and observe).
- 50 s later (10:12:11) the coordinator's own shell (pid 20317, parent claude 51558) started the next `repo run repo-mcp:install` that is the flight holder now (pid 20319).

Verdict: not the warden, not the heal watcher, not the install lease or flight, not a watchdog. The signal came from outside the repo tooling (a shell, a task runner that was stopped or closed, an agent harness stopping its background task, or a person); the timing next to the coordinator's restart makes the coordinator's own task stop the likely sender, but a raw `kill` leaves no trace and cannot be proven after the fact.

Fix: the cancelled install always names the sender now, English and German, and says so when none of the repo tools sent it.

- `scriptProcessSignalSenderNoticeV1` (watchdog) with new schema notices `Notice.sentBy` and `Notice.sentOutside`; `signalSenderNoticeV1` (script process) reads the kill record that targets this pid or its group (`killSenderV1`), otherwise names pid, parent pid and parent command and states that no repo tool sent it. It is printed on every SIGTERM that has no warden cancel record (the warden case keeps its own attributed text).
- Tests: `🐕️watchdog/🧪️tests/signal-sender.test.ts` (3 pass); the real-subprocess test of `🟦️.ts` (22 pass) now requires the sender sentence in both languages for SIGTERM and bounds the notice lines.
- Not done: the Rust door (`repo run` wrapper) still prints its plain cancel line; it cannot read the sender of a signal without `SA_SIGINFO`, and the TypeScript child it forwards to now names it.

## 2. Two installs on one machine

They already share one in-flight install: `repo run repo-mcp:install` queues on the machine-wide flight lock of the installation root, waits ("Waiting for the repo install", every 10 s) and then observes the record of the install that ran. Nothing in that path signals a holder. In r10b the wait was the 45 lines at the top of the log (450 s behind an earlier holder), after which it became the holder; the current state is the same pattern (holder 20319, its child install 43733, a waiter 42527). A waiter whose own `timeout -s KILL N` ends before the holder does is killed by that wrapper, not by the flight. Install runs of 35-65 min need a cap above 4000 s (`timeout -s KILL 7000` is right; 3500 s is below the median).

## 3. Where the 56 minutes go (r10b)

| Part | Time | Evidence |
|---|---|---|
| Queue behind the earlier flight holder | about 450 s | 45 "Waiting for the repo install" lines |
| Sealed snapshots of the TypeScript implementation (8 modules, 1028-4698 files each) | about 130 s | `Promoted the sealed snapshot` lines (47+22+11+3+15+8+18+6 s) |
| Source capture and source admission of 593 crates (cfg, read, complete per unit) | about 560 s (command clock) | `cargo:source-admission` rows, clock at the first `Compiling` line 570 s |
| Cargo | 2560 s (43 min) for 30 compiled units out of 632 planned | 2 of 10 cores granted; host load average 29 (145 samples); 140 `waiting Ns for cargo-growth` notices of 0-7 s only (about 3 min in total) |

So the time is CPU starvation of a 2-core compile on a host at load 29, not capacity waits, and only 30 units compiled: the compile was not a full rebuild.

Snapshot root hypothesis (`~/.l/3f08/c/<hash>/` differs per install): refuted by the lane data, no change made.

- The root is the first 12 hex digits of the source digest, so it changes with every source change.
- Cargo's identity of a unit does not depend on it. The fingerprint `path` of `semio-framework-value-source-turn` is `8918991013089955631` in lane `q82f781` (built at 09:15 from another root) and in lane `q26ff72` (root `5455e22211db`), both with the same metadata hash directories (`dd16f782e942170c`, `f7728cc0cc993c3f`), the same profile and rustc hashes; fingerprints use `checksum: true` (content, not mtime) and relative dep-info paths. The unit cache keys are content addressed and canonicalise the workspace root (`--remap-path-prefix`, fixtures of `📐️canon`).
- The `Compiling ... (/Users/ueli/.l/3f08/c/...)` lines show the path of the changed crates only; the other 600 units were fresh. A stable root or a path remap would change nothing.

What does cost: every changed leaf crate rebuilds its reverse dependencies (here the chain from `value-source-turn` up to `repo-dashboard-cli`), and each install pays about 10 min of source capture and admission before the first rustc. Candidates for the next round, not done: a persisted admission verdict per unchanged crate (skip the 593 re-reads when the crate's source digest is unchanged), and giving the native compile more than 2 cores when the host cores are idle.

## 4. Peers' half-landed Rust edits (coordinator item)

Both failures (`retained_output` at 09:07, `error[E0433]: cannot find delivery in owned_growth` in `semio-build-scheduler` at 10:12) are errors cited in a file that was NOT the edited one: the cause was fixed in another file. The door already had a recapture loop (`install_with_recapture`), but it only recaptured when the cited file's mtime was later than the start of the run, so these errors were final failures. Also the door kept its own copy of the quiet window (20 s, poll 5 s, 30 s maximum), a second policy next to the readiness loop's.

State before: the readiness loop classifies a failed stage as `source-in-flux` with `🛰️sidecar/🚦️ready/🌬️source-in-flux/🧬️schema/🔣️.json` (cut after a quiet tree, rules, 10 min window, ignored segments), and every readiness stage (native, repo-mcp, dependencies, tools, workspace) is started behind that quiet cut and classified after failure. The `repo-mcp` stage runs `repo run repo-mcp:install`, which passes the door, so it had the recapture loop too. The native stage compile (`nativeFallbackBuildV1`) has no loop of its own: its failure goes through the ready classification (no counted attempt, retry after the next quiet window).

Change (Rust door, `🛂️admission/🔁️reinstall`):

- The quiet window, poll and maximum before every capture now come from the in-flux policy (`settleMilliseconds` 20 s, `settlePollMilliseconds` 5 s, `settleMaximumMilliseconds` 300 s), read at build time with `include_str!` of the one schema file; `quietWindowSeconds`, `quietPollSeconds` and `quietMaximumSeconds` are removed from `reinstall.json` (the walk bound is now `walkMaximumSeconds`). No copy of the policy exists.
- Classification `flux_cause`: the first compile error (the schema's rustc rules: `error[E....]` and `--> file`) whose file lies outside the ignored segments and changed after the capture or within `recentMilliseconds` (10 min) is source in flux; otherwise the first error is in flux when any file of the install closure changed after the capture (the cited file may not be the edited one).
- Reaction: the install waits for the tree to settle (the quiet gate at the top of the loop), captures again from a fresh snapshot and rebuilds; units of unchanged crates are served by the lane and the unit cache, so only the affected crates compile. At most `recaptureMaximum` (3) times when the tree moved since the capture, `recaptureRecentMaximum` (1) time when the cited file was only recent. The progress line is the policy's own `flux` text (EN/DE) plus `Attempt N of M ...`; the final failure names the file and whether it was still changing.
- Tests (`cg.sh test -p semio-framework-repo-cli-build-request`: 58 pass): the schema rules the door implements equal the ones in the policy file; recent file in flux and an old one real; a file changed after the capture makes an old cited file in flux; ignored segments and errors without a location never are; the real sandbox install that fails on a late edit is recaptured and succeeds, and a persistent edit ends with the file named.
