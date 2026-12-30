# Machine state resolution and disk reclaim (2026-12-24)

## Cause

There were four resolvers (TypeScript, mjs, Rust, Go launcher) and none read a record of the machine's choice. Without `SEMIO_MACHINE_STATE_DIRECTORY` Rust and mjs used `<checkout>/.cache`; Go and TypeScript did too because `<checkout>/.cache/b` exists ("provisioned"). `node_modules` links into `~/Library/Caches/semio/state/3f08bbea`, so the Go namespace check failed with `exact declared managed workspace generation path required`. That broke the warden's reclaim and `repo mcp` tools.

## Change

Order in all four resolvers: variable, then record, then the previous behaviour.

- Record: `<checkout>/node_modules` linking to `<state>/b/d/m/j/<20 hex>/node_modules`. No record for the checkout's own `.cache`, a vanished state, or an explicit `SEMIO_CACHE_PLACEMENT`.
- Conflict (error naming both paths): the consumer records of that state all name other checkouts; at launch also a fresh `state-choice` marker that names another directory.
- Shared vectors `🏠️machine-state/🧪️tests/🧫️fixtures/record.json` (TypeScript, mjs, Go, Rust, Python).
- Launcher `🔗️workspace.mjs`, `🧊️runtime.mjs` and the Go namespace check use the resolver. `TestWorkspaceForeignState` now declares a state, since a link alone is the record.

Reclaim:

- A worker's hard run also covers `dependencies` (`workerHardAreas`), through the existing collector, in both the state store and the old checkout store.
- New outcome `missed`: exit 0 but less than `--reclaim` gained (`futile` stays for less than the useful minimum). `repo cache gc --reclaim` prints "Reclaim target missed". Exit code unchanged.
- `repo doctor`: warning `capacity.reclaim-failing` after 3 unsuccessful runs, with the last log line (Rust).

Read-only dry inspection of the dependency stores: the state store has 4 superseded candidates (`2242579802…`, `89c7473e79…`, `ad44ba05a9…`, `de1eebaf73…`); the checkout store has none and keeps `97d7c8…` and `99ba16…`. Nothing was deleted. The other large areas (`b/r`, `b/p`, `~/.l/3f08`) were not analyzed.

## Tests (bun, one file at a time; Go with the canonical overlay)

Pass:

- machine-state: record 14, resolver 22, placement 3, protection 36, bare-mount 4
- Go launcher package: all
- launcher `managed-workspaces` 5
- watermark: missed-target 1, worker-hard-run 3, directory 3, skew 4, failure-backoff 4, host-backoff 7, repeat-futile 4, below-hard-stuck 4, collectable 2, memory-deferral 4, reclaim-entry 1, host-bound 1, host-running-scope 1, Python scenario replay
- cache-gc `reclaim-target` 2

Fail, not caused by this change:

- machine-state spelling: 16 other files join `.cache` directly
- launcher install: compiled seed `seed: true`; runtime in declared state (the bare-mount handling moves `state/b/t/m` aside)
- watermark `🟦️.ts`: controller replay of "a futile hard reclaim retries…" and "free space hovering…" (also fail with the old outcome rule), child-process timeout, log header `start undefined`, backing `null`
- watermark compact-backoff, inode-admission, host-areas: missing exports; handoff: obsolete `images` port
- doctor `🟦️.ts`: does not load (`graph.image-missing` command `{command}`); fixtures carry `attachedImages` unknown to the schema. The new rule, policy and case validate on their own.
- door startup: module budget 25 already exceeded; this change adds one module (the mjs import)

Rust: parse check only (machine-state, doctor probes and analysis). Not compiled; the Rust record test has not run. The new doctor oracle entry was written by hand.

## Not active yet

- `repo` Go launcher: needs reinstall. Until then the reclaim and `repo mcp` without the variable keep failing.
- Rust resolver, doctor warning: need a build and promotion.
- The warden replaced itself at 18:30 (new pid 37376; not restarted by hand). It still calls the old `repo`.

## Activation safety (follow-up, replaces the earlier "copy before promotion" note)

The fleet identity and the machine pointer belong to the checkout, not to the cache state. Stated once as `record.checkoutOwned` in the machine-state schema (`.cache/f/identity`, `.cache/f/machine.json`; Go mirrors it): a record never moves them, only the variable does. No file was read for content, copied or moved.

- The launch resolver and `machineStateDeclareV1` no longer declare a recorded state in the environment, since a declaration would move those files for every child.
- Two Rust readers that joined onto a resolved parent were fixed: the dashboard fleet source and the backlog status origin. All other readers pass the full path or join `<checkout>/.cache` directly.
- The mesh sidecar (`meshIdentityPathsV1`) reads the variable only and then the checkout, which now matches.

Verified with fake files (TypeScript and mjs 15 tests, Go launcher package all pass). Read-only check on this checkout: without the variable all identity files and `machine.json` resolve to `<checkout>/.cache/f` and exist; with the variable they resolve to `<state>/f`, where they are absent, exactly as before this change. Rust is parse-checked only.
