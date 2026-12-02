# fseventsd growth: which semio tool is a bad FSEvents client

## Verdict

The culprit is the replica daemon (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts`, the `watch(settings.worktree, {recursive: true})` call). On Bun/macOS a recursive `fs.watch` is one FSEventStream on the whole repository root. FSEvents filters by stream path only, so `fseventsd` queues every event under `.cache`, `.git`, `node_modules` and `target` for that client and the daemon drops them in userspace afterwards (`ignoreWatchEventV1`, `.cache/f`, `gitPrivateV1`).

Measurement (20 s, one recursive `fs.watch` of the repo root, events by top-level path): 5155 events, of which 5001 (97 %) were `.cache/b/d`, 44 `.cache/f/boot`, 25 `.cache/f/ready`, 24 `.cache/f/sidecars`; all of `semio`, `🎓️teaching`, `.🧬semio` together under 30. About 250 events per second of pure build-cache churn reach every whole-root client. The host (16 GB) additionally runs a replica daemon whose callback runs on a loaded Bun event loop; any delay there lets `fseventsd` queue per-client history, which is the growth mode of `fseventsd`.

A second whole-root recursive watch had the same flaw: `repo watch` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🟦️.ts`, `watchBuildInvocationV1`). It is on demand, not running now, and filtered the generated trees only after delivery as well.

The native watcher `semio-repo-watch` (pid 47011) is not the culprit: it passes `FSEventStreamSetExclusionPaths` for `.git`, `.cache`, `.r`, the tickets folder, the repo cache and `bazel-*`, drains onto a dedicated user-initiated dispatch queue, hands frames to one writer thread and bounds its memory (`QUEUED_LIMIT`, overflow turns into one loss frame). Two weaknesses, neither the cause: only 8 exclusion paths are possible (the Rust code `take(8)`s them while the host passes 9, so `bazel-semio` is not excluded natively), and name based exclusions (`node_modules`, `target`) are applied after delivery.

## Inventory

| Watcher | Tree | Excludes `.cache`/`.git`/`node_modules`/`target` | Drain / stall |
|---|---|---|---|
| Replica daemon, `🔁️replica/🟦️.ts` (before) | whole worktree, recursive | no, userspace filter only | JS callback on the daemon loop; Bun queues events; stalls when the loop is busy (sweeps, hashing) |
| Replica daemon (after) | top-level directories, recursive each; root and `.git` shallow; `.git/refs`, `.git/objects` recursive | yes, top-level via `watchLayoutV1("replica")` from the watch policy | same callback, but `.cache` events are no longer delivered |
| `repo watch`, `🧭️selection/🟦️.ts` (before) | whole root, recursive | no, userspace filter | bounded change set (errors past the limit), callback is light |
| `repo watch` (after) | as above with the `nx` consumer list | yes | same |
| `semio-repo-watch` (resident graph service, Rust, FSEvents/inotify/RDCW) | whole root, one stream | yes: 8 native rooted exclusions plus name filter | bounded queue, QoS user-initiated, replay on `UserDropped` (max 8 in a row, then a loss frame) |
| Vite `semio-source-watch` plugin | source top-level directories, recursive each | yes (`UNWATCHED_REPOSITORY_SEGMENTS` from the watch policy) | dev server only; already the pattern copied here |
| Plugin build watch plan (`🔌️plugin/🏗️build/👁️watch/📋️plan`) | one non-recursive watch per source directory (up to 32 768 files) | by plan globs | debounced |
| Source drift watch (`native-build/📥️source/👁️drift`) | one non-recursive watch per input directory | by input list | queued, `persistent:false` |
| Vite backbone storage, extension install root | one directory each, non-recursive | n/a | debounced |
| nx outputs observation (`🔌️nx/📦️outputs/👁️observation`) | one declared output directory | n/a | per scope |
| Native-build witness `🍎️events/🍞️bun` | `FSEventStreamCreateRelativeToDevice` for the whole volume, short lived | n/a | bounded slices, callback counters, closed in the same program; not long running |
| nx daemon | `useDaemonProcess: true`; not running on this host; ignores come from `.gitignore` (`.cache` is listed) and `.nxignore` (`/.🧬semio/**`) | yes | not running |
| Rust `notify` crate | none (no `notify` in `Cargo.lock`) | | |
| chokidar, `@parcel/watcher` | not installed | | |

Process facts (no root): `lsof -c bun` and `-c node` show only KQUEUE descriptors (the event loops); FSEvents streams are Mach ports and are not visible without root. Running daemons at the time: replica supervisor chain (pids 36466, 37657, 37673 and children), `semio-repo-watch serve` (47011), the warden (81200), fleet entry (1729). A restart of the replica daemon is needed for the fix to take effect.

## Fix

* New module `🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts`: `watchLayoutV1`, `planWatchRootsV1`, `openWatchSetV1`. It splits the recursive watch into the root (shallow), every top-level directory that is not excluded (recursive), and expanded directories (`.git`: shallow plus `refs` and `objects`); a new top-level directory gets its own watch (its event is reported first, so the consumer sweeps it), a removed one loses it. One error callback, reported once.
* `build-cache` of the watch policy (`node_modules`, `.nx`, `.cache`, `target`, `dist`) now lists `replica` as an unwatched consumer. The replica callback already discarded `.cache/f`, and everything below those names is never replicated, so no information is lost.
* Replica daemon and `repo watch` use the set. The phase fixture of `repo watch` binds the new function instead of `fs.watch`.
* Remaining leak, by design: nested `node_modules`/`target` below a watched top-level directory are still delivered by FSEvents (streams cannot exclude by name); the userspace filters drop them. The bulk, `.cache`, is gone.

## Tests

* `🌳️roots/🧪️tests/🟦️.ts` (bun): fixture plan cases, third-party `ignore` oracle, real file events (`.cache`, `node_modules`, `.git/hooks` silent; `src`, `.git/refs`, `.git/index`, root file delivered; later directory watched, removed, re-created; failing watch reported once). 7 pass.
* `🌳️roots/🧪️tests/🐍️.py` and `🧫️fixtures/🔣️.json`: language-agnostic plan fixture with an independent Python implementation.
* `👁️watch-policy/🧪️tests/🟦️.ts`: 28 pass after the policy change. `🔭️watch/🧪️tests/🎟️phase`: 19 pass. `🔁️replica/🧪️tests/👁️watch-ignore.test.ts`: pass. The replica daemon harness suites were not run (they need the repo build harness).

## Appendix: with root

* Reset the daemon, it rebuilds its in-memory state from the on-disk event log: `sudo killall fseventsd` (launchd restarts it). Do it after restarting the replica daemon, otherwise the same client refills it.
* Keep Spotlight away from the caches: `sudo mdutil -i off /` for the volume, or the already created `.cache/.metadata_never_index`; check with `mdutil -s /`.
* See the clients: `sudo lsof /dev/fsevents` (macOS lists the fsevents clients) and `sudo fs_usage -w -f filesys` filtered by `fseventsd`.
* Exclude a folder from the history log permanently: `sudo touch <volume>/.fseventsd/no_log` (volume-wide, disables replay, so the replica watcher then declares a loss on every `UserDropped`; prefer not to).
