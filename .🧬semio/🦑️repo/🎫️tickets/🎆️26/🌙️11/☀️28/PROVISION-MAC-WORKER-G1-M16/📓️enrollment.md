# Mac Worker Enrollment G1 M16

The Apple silicon Mac mini `Uelis-Mac-mini.fritz.box` (`192.168.178.192`, `192.168.178.137`, 16 GiB, macOS 27.2.1) is worker `g1-m16` of group `g1` at `~/Documents/semio`, the only semio repository on the machine. `g1-m01` to `g1-m15` were registered in the store before, `g1-m16` was not.

## Join

- The kit of `v1/bootstrap/kit` (code `3d8bab123ac5`) passed all 14 checksums. `🐚️provision.sh` in this folder is the wrapper that was run.
- `1114-new-mac-worker-prompt.md` names `SEMIO_FLEET_NFS_HOST`. The current code reads `SEMIO_FLEET_STORE_ADDRESS`; with the old name the first plan stopped with exit 1 at step 4 (`Resolved address of the store role required`). Nothing had joined.
- The second plan exited 0: 0 conflicts, relation `equal` at `5176def11ec0`, 1 local edit. That edit was `🚪️shims/cargo.cmd`, checked out with CRLF by git (`eol=crlf`) while the fleet holds LF. It was set to the fleet's bytes (sha256 `b3fcf89f…`) before the join, so nothing was published.
- The real run adopted 308,607 identical files, took 243,013 from the fleet, published 0, had 0 conflicts and 1,812 stale files (local bytes in `.cache/f/lost/adopt-2026-11-28T21-49-08-989Z`).
- The provisioner exited 3: its own native bootstrap (exit 1) was last seen waiting for the graph service. The readiness supervisor ran the same stages and finished them without a failed attempt.

## Verified

| Check | Result |
|---|---|
| `preflight` (fleet) | 23 checks, 0 failed, 1 warning (time synchronisation needs root to read) |
| `verify` | no drift, 554,777 shared paths agree; 9 overlong paths refused |
| readiness | `ready yes 0/5`, `.cache/f/native-bootstrap.done` present |
| worktree access | ok (Documents consent in place) |
| event visibility | p95 1.2 s and 2.5 s in two runs, limit 5 s |
| remote cache | reachable and authorised from the login session (not from launchd, see Open 1) |
| `repo fleet status` | `g1-m16 macos: ready, calm` |

Seven preflight git checks were skipped (guards not readable in that run). Preflight timed out on three checks under load with 15 s and once with 60 s; the same checks passed at 60 s before and after.

## Resolved After The Join

1. **Build worker.** From 23:00:18 UTC `build-agent.log` repeated `worker reconnecting: Was there a typo in the url or port?`. The pinned bun reached the server from the login session; from a temporary launchd job (removed) every connection failed with `FailedToOpenSocket`. This points to macOS Local Network privacy; the permission was not read. The settings pane was opened for the owner. `worker registered` at 00:06:15 UTC and again after the service restart at 00:20:25 UTC, with established connections to 8981 and 6094. No test job was submitted; by 00:32 UTC the scheduler had given this worker jobs of its own: 61 started, 61 finished in the last 400 worker log lines, 29 refused (memory or pressure while the background workspace refresh ran).
2. **Git view.** The index carried the sizes of the old clone, so about 460 paths were listed as modified only here. The owner said to accept the fleet's state. `.git/index` was moved to `.cache/f/lost/index-manual-1795910758`; the replica rebuilt it with an identical stage (`ls-files -s` hash equal) and published nothing. `tech.semio.fleet.replica` was restarted once for a full view. Afterwards HEAD, stage tree and manifest equalled `g1-server`, and the five differing buckets of `g1-m16` (#63, #73, #110, #145, #220) carried the values `g1-server` had shown minutes before. The verdict still reads `diverged`, like `g1-server`, `g1-m10` and `g1-m15` at that time. Cause for new clones: adoption keeps the stat data.
3. **Published by `g1-m16`.** Six ticket and generated-file events, the rest git objects (1230 events at 00:56 local). `🗂️schema-document-index.json` came from the workspace build; `g1-m14` put the fleet's version back and this Mac holds it.
4. `git write-tree` was run once by hand during a check; it can only add tree objects.

At about 00:32 UTC `view.txt` of `g1-m16` and `g1-server` differed in 0 lines. Against `g1-m10` 5 lines differed, all only on the side of `g1-m10`; git here reports those paths clean. The last readiness read was `ready: true`, with the workspace stage refreshing in the background because its inputs changed; that refresh had not ended.

Final preflight: 23 checks, 0 failed, 1 warning, 7 git checks skipped. `repo fleet status`: ready.

## Open

1. Host name clash with `g1-m06`: `repo fleet hostname apply` (asks, needs sudo).
2. `1114-new-mac-worker-prompt.md` should name `SEMIO_FLEET_STORE_ADDRESS` and the Local Network permission; preflight does not detect the missing permission because it runs in the login session.
3. The repo MCP server exposes 0 build tools: `catalogue rows neither exposed nor excluded: fleet broken, limits`.
