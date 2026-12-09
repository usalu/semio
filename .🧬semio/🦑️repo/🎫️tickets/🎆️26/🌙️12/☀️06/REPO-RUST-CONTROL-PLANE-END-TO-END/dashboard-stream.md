# 🎛️ Dashboard Stream E: Tickets, Goals, Claims, Agent Sessions

## Changes
- Four new first-class views (`Body::{Tickets,Goals,Claims,Agents}`), module `🖥️terminal/🗂️plane/` (+ `📥️read/`), following the Fleet patterns (slot/job, cancel with Esc, projection cache in `refresh_pane`).
- Prefix keys (keymap JSON, remappable): `B` tickets, `H` goals, `L` claims, `I` agents. In-view keys: `r` refresh, `Esc` close detail/cancel load, `o` scope, `g` group, Left/Right fold goals, `Enter` drill down, `n` new ticket (launcher `repo:ticket.open`, goal prefilled), `t` start task, `c` close/reopen (launcher Spawn path).
- Reads are in process: tickets/goals via `dashboard_repo_domain` (new `goal_forest_of`, built on `build_goal_tree`), claims via path-mounted `file_claims`, agents via `agent-sessions` registry. No shell-outs.
- Labels en+de (~55) in the labels crate; actions `show-tickets|goals|claims|agents`.
- Event-driven refresh: background fingerprint thread (ticket/goal mtimes, claim dirs, session records excl. heartbeat) wakes the UI via `Waker`; session exit invalidates.
- Plugin-registry publishing no longer spawns `bun`; it runs the native `repo run <project>:generate`.

## Tests
- Fixture `🧪️tests/🧫️fixtures/🗂️plane/🔣️.json` (language-agnostic, en+de expected rows).
- 9 `plane_windows` tests in the laws crate: pass. Goal-forest test in repo-domain: pass. Plugin-registry (3 incl. new native-binary test): pass. labels 8, preferences 26: pass.
- Failing, not caused by this change: 10 `sources::*` (caller-owned source editor artifacts required) and 2 repo-domain ticket tests (`physical ticket ancestry required`, `ticket not found` expectation).

## Headless screen (tickets, en)
```
Tickets: open (3)
o scope · g by goal · Enter detail · n new ticket · t start task · c close or reopen · r refresh
 open 26/12/06/ADD-VIEW  Add the tickets view  APP/UI
 open 26/12/04/SHIP-CORE  Ship the core  APP
 open 26/12/03/LOOSE-END  A ticket without a known goal  (no goal)
```
(Full render: test `the_headless_screen_draws_the_rows`, env `PLANE_SCREEN_WRITE`.)

## Gaps
- No OS file-watch or event-bus infrastructure exists; the fingerprint thread is the closest event-driven option.
- Claim `directories()` logic is replicated from the claim command; should be hoisted into `file_claims`.
- `repo cargo` is broken (pinned partition holds no kernel); verified with direct cargo and the rustc-ingress override.

## Follow-ups

### Done in this pass
- Claim sources dedup: `file_claims::Directories::resolve(root, env)` (local folder, fleet origins, store probe, read model, skipped reason), `watched()` and `is_journal_file()` live in `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims`; the claim command and the dashboard Claims view both call them, so the dashboard now reads warm through the claims read model (`observe`/`read`).
- Event-driven refresh: no OS watcher existed (only the TS `watch-policy`). New neutral crate `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch` (FSEvents on a dispatch queue, inotify with a shutdown pipe, overlapped ReadDirectoryChangesW; FFI only, no `notify`). Network mounts (statfs type on macOS/Linux, `GetDriveTypeW` on Windows), missing folders and native failures (e.g. watch-limit exhaustion) use the fingerprint fallback (2 s). One debounced notification (120 ms). Tickets/Goals (Work), Claims and Sessions (Agents) subscribe per domain while a window shows them; the fingerprint thread is removed.
- Tests: folder-watch fixture (8 scenarios, native and fingerprint), `🐍️.py` stdlib oracle (0 mismatches), burst/stop law; plane read tests; Linux and Windows backends type-check (`cargo check --target x86_64-unknown-linux-gnu` / `x86_64-pc-windows-gnu`) but were not run.
- Failing tests, real causes: the 10 `sources::*` tests required `SEMIO_TEST_ARTIFACT_DIR` (set only by the repo runner) and now fall back to a temp folder; the 2 repo-domain tests failed because macOS `temp_dir()` lies below the `/var` symlink and the store rightly rejects symlinked ticket ancestry, so the test root is canonicalized. All pass (136 laws, 7 repo-domain).

### Open
- A subject that does not exist yet (fresh checkout without `.cache/f/claims`) stays on the fingerprint until the view reopens; upgrade to native once it appears.
- Claims fingerprint on NFS re-lists origins every 2 s; a push channel from the fleet store would replace it.
- Claims view ignores the read model `Status` (stale/pending counts); show it like `repo claim list` does.
- Native backends untested on Linux/Windows hosts (type-check only); run `cargo test -p semio-framework-filesystem-folder-watch` there.
- `repo cargo` is still broken (pinned partition); builds used the rustc-ingress override.
