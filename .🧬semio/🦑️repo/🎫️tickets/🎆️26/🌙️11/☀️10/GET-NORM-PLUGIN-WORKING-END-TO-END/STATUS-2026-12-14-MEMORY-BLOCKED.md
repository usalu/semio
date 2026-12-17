# Norm Plugin End to End: Status 2026-12-14 (Blocked on Host Memory)

## Blocker
- `fseventsd`, the root daemon, leaked from 4.3 GB to 11 GB of compressed memory within a few hours. The compressor occupies about 7 GB of physical memory and swap is at about 5 GB.
- The capacity gate needs 3276 MB (floor) + 2304 MB (run) of available memory. The host offers 3.6–4.5 GB, so `accept-release-norms` is refused with `memoryUnreachable` and every `repo cargo` call is refused.
- Tried without effect:
  - stopping `git fsmonitor--daemon`;
  - stopping and restarting the `repo service host`;
  - stopping the fleet uploader;
  - running `repo cache gc` twice and a rust image gc, which detached and re-attached the image;
  - replica handovers;
  - stopping the idle MCP server.
- Remaining suspect subscriber: the Claude desktop app, which has had the project open for about 12 hours.
- Fleet offload is unavailable: the scheduler answers 401.
- **Unblock:** run `sudo killall fseventsd` (launchd restarts it) or reboot.

## Verified Green
- The norm TypeScript suite, 70 test files, all pass. This includes the wire-twins drift, the schema-sync, the insert-bindings feature (after the fix in `INSERT-BINDINGS-FIX-2026-12-14.md`) and the 10 sqlite snapshot suites (410 tests).
- `repo run repo-mcp:install` succeeds (`REPO-INSTALL-CONSISTENCY-FIX-2026-12-14.md`).
- Release run 8 executed 21 of 22 graph steps. The final acceptance step failed only on the `semio-os-flow-host-session` source boundary, which is fixed now (`FLOW-CRATE-BOUNDARY-SPLIT-2026-12-14.md`).

## Pending (Needs Memory), In Order
1. Compile the new crate splits with `cargo check`: the flow splits from `FLOW-CRATE-BOUNDARY-SPLIT-2026-12-14.md` and the norm and dashboard splits from `SOURCE-BOUNDARY-AUDIT-2026-12-14.md`.
2. Run `repo --tool=semio --workers=off run @semio-tech/semio-tech-play:accept-release-norms --configuration=release --parallel=1`.
3. en1990 workspace with `--no-fail-fast`. Fixes are pending verification in `EN1990-TEST-FIX-2026-12-14.md` and `FRAMEWORK-UI-ARENA-AND-SCHEMA-CLOSE-FIX-2026-12-14.md`.
4. en1991 DSL golden bless and full run (`EN1991-TEST-FIX-2026-12-14.md`).
5. Rust sweep of en1992 through vdi3805, mechanics and the contract crate (`RUST-SWEEP-2026-12-14.md`).
6. en1997 `bless_semantic_contract` and the din16798 vectors rerun (`MUTATION-VECTORS-PRODUCED-2026-12-14.md`).

## Follow-ups Noted
- Admission counts `include_str!` toward the source boundary, but `repo limits` and the messages say it doesn't. One of them must be aligned.
- About 1500 staged files have older mtimes than HEAD (Dec 8–11 copies). Several were restored from HEAD where callers needed them; see `REPO-INSTALL-CONSISTENCY-FIX-2026-12-14.md` and `CAPACITY-DECISION-CRATE-SPLIT-2026-12-14.md`.
