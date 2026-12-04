# 👁️ Replica Watch Policy: No Never-Replicated Trees, No Symlinks

## Change
- `🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🧬️schema/🔣️.json`: classes `ticket-generated` (`🗑️generated`) and `build-output` (`test-results`, `.venv`, `__pycache__`, `build`, `out`, `coverage`, `bin`, `obj`, `pkg`, `storybook-static`, `📤️dist`) list `replica` in `unwatched`. The replica never publishes these classes, so watching them only made fseventsd queue their events for the replica. `REPLICA_WATCH_LAYOUT_V1` derives the exclusion unchanged.
- `…/👁️watch-policy/🌳️roots/🟦️.ts`: `directoryOf` uses `lstatSync`; a top-level symbolic link (for example `bazel-out` on hosts where Bazel makes it a link into its output base) is never watched, at open or when it appears later.

## Tests
- Law (`👁️watch-policy/🧪️tests/🟦️.ts`): every named class with `replicate: never` is unwatched by the replica. `repo test-file`: 29 pass, 0 fail.
- `🌳️roots/🧪️tests/🟦️.ts`: new test "a top-level symbolic link is never watched". 5 pass, 3 fail. The 3 failures are the real-file-event tests, including the two that existed before. Each waits for an FSEvents delivery that never comes on this host.

## FSEvents is saturated on the coordinator (03:43, load 61–69)
`fsevents-latency-probe.ts` (bun fs.watch, system tmp): shallow watch delivered after 2174 ms; recursive watch delivered nothing within 30 s. fseventsd holds 3.9–6.1 GB RSS after 1 d 16 h. No file-event test can pass on this host until fseventsd recovers; restarting it needs root (`sudo killall fseventsd`, launchd restarts it). The replica keeps working through its four poll tiers, which never depend on file events.

## fseventsd attribution (04:35)
- fseventsd 7.16 GB RSS after 1 d 18 h on the coordinator (was 4.9–6.1 GB at 02:50), still rising. Our FSEvents clients are now bounded: the replica watch skips never-replicated trees and symlinks, git fsmonitor is capped at 256 MB by the replica (live daemon 24 MB), and the native-build volume witness opens `sinceNow` streams with capped callbacks.
- Every `.cache/b/*/m` image and the CAS volume carry `.fseventsd/no_log`. The lane checkouts under `~/.l` (full repo copies per test or agent run, 331 GB on the coordinator) and the worktree itself live on the logged Data volume (`disk3s5`). A no-log lane volume `~/.lv` (`~/.lv.asif`, mounted 00:59) exists but no framework code uses it yet and no ticket names it. Moving the lanes onto it would take lane churn off the logged volume.
- Attribution per client and per volume needs root (`/System/Volumes/Data/.fseventsd` is unreadable, `fs_usage` needs root), and so does releasing the memory (`sudo killall fseventsd`; launchd restarts it).
