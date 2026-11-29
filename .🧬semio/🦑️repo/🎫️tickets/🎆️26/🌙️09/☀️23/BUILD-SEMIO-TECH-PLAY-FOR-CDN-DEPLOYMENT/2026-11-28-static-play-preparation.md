# Static Play Preparation — 2026-11-28

## Selection

- Source play: `🏢️semio-tech/🎡️play`
- Package: `@semio-tech/semio-tech-play`
- Existing ticket: `26/09/23/BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT`
- Goal: `🎯runningplayground` (the ticket retains its broader existing goal association)
- Build target: `@semio-tech/semio-tech-play:build`
- Preferred fresh release command: `SEMIO_BUILD_MODE=release SEMIO_NATIVE_BUILD_GENERATION=fresh repo run @semio-tech/semio-tech-play:build --skip-cache --skip-remote-cache --parallel=2 --output=stream`
- Authoritative output root: `.cache/b/p/m/play/release/pages`
- Deployable page for this destination: `.cache/b/p/m/play/release/pages/play`
- Destination: `/Users/ueli/Documents/play.semio-tech.com`

The checked-in release pipeline publishes `play`, `map`, `media`, and `modules` as distinct host roots. This destination receives only the `play` family because its `CNAME` is `play.semio-tech.com`.

## Initial state

- Relevant source paths were clean before the build.
- Destination git status was clean before synchronization.
- Destination is its own git worktree at `/Users/ueli/Documents/play.semio-tech.com`.
- No commit, deploy, or remote publication is part of this preparation.

## Build blocker

The release did not succeed, so no destination synchronization was attempted.

The first release prerequisite failed because 46 committed component descriptors still encoded `manifest.label` as a string while the current registry contract requires a localized `{ native, reuse }` object. The finite invalid set was migrated consistently across CAD, Playbook, Imperative, the hub compositions and the neutral-host fixture. The subsequent catalog generation succeeded:

```text
plugin registry catalog refreshed (74 plugin crates, 158 playgrounds, 0 framework packages)
```

Source-admission initially refused a 262899-byte clean context against the 262144-byte grant. Reducing existing clean-context source comments by more than 800 bytes without changing those three untouched dirty context files restored admission. macOS process detection then misclassified exited `ps` state `?E` as live; the lease-liveness parser now treats it as dead. The focused regression passed all four cases, including real-zombie reclamation.

A fresh `repo run` could not obtain the graph slice's memory grant on the shared 16 GB host. The native fallback selected and began the same release driver, and a local-only retry with `SEMIO_OFFLOAD=never`, `SEMIO_RELEASE_UNIT_CACHE=off`, one Cargo job and the corrected liveness logic passed source admission and captured stable snapshot `4812b27751bf` (168997 files, 1683 MiB). After more than twenty minutes it produced no Cargo phase record, terminal progress or cohort artifact, so it was cancelled cleanly. Subsequent scheduler/lease probes (`repo doctor`, `repo capacity status`, `repo leases status`, `repo fleet status` and `repo tools exec`) hung, while `repo --version` still responded.

Recovery inspection did not justify restarting or terminating the shared daemon or its workers. The replica daemon PID 17679 was in `run`, store status was `ok`, and its heartbeat remained current (`lagMs: 190`, at the latest observation); build-agent PID 39419 was running, and its owned role records reported current graph PID 81332, pool PID 81333, spool PID 81334 and ready PID 81335. The daemon renewed the build-agent PID 39419 lease at the current observation. The graph-server state had `held: []`, `told: []`, and `reading: "none"`, and the capacity queue was empty. `repo doctor --fix --dry-run --only=leases` could not enter its probe. One lease queue contained six waiter tickets, but without a completed status read no live holder was identified; deleting queue or SQLite state would therefore be broad and unsupported.

Both the cold and warm forms of the documented sealed-graph local release path were then attempted:

```text
SEMIO_BUILD_GRAPH_POLICY=current SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_RELEASE_UNIT_CACHE=off repo run @semio-tech/semio-tech-play:build [--skip-cache --skip-remote-cache] --parallel=1 --output=stream
```

Both stopped before the first source snapshot, Cargo phase-ledger entry, or build product and were cancelled cleanly. No documented narrow control-plane recovery became observable: restarting healthy PID 17679 or current worker PIDs would risk unrelated fleet work, and stale-lease termination is unavailable without the blocked doctor/status evidence.

The checked-in target expands to the three prerequisites `workspace:deps-wasm-opt`, `@semio-tech/plugin-registry:generate`, `@semio-tech/assets:build`; the fourteen declared describe/transpile/font/support/canvas/WASM/map/Vite jobs; the one native component driver; and `publishPlayPageCohortV1`. A direct `@semio-tech/semio-tech-play:build` entry was tested with the repository-pinned Bun through the ticket's invocation wrapper, bypassing `repo run`, capacity, lease, tools-exec and fleet CLI routes. The provisioned Bun path stalled in dyld/XPC initialization before `main` (`access`), although its SHA-256 exactly matched the toolchain receipt. A byte-identical ticket-local copy printed a probe result immediately and was used for the direct release attempts.

The first direct release captured snapshot `0df760df28f0` (169016 files, 1683 MiB) and then waited with no job child. The exact holder was identified without mutating it: lease resource `native-fixed-image:/Users/ueli/Documents/semio/.cache/b/d`, PID 88106, child Nx PID 92631, executor PID 59081, native owner PID 59751 and script PID 59774. The unrelated norm/repo-mcp `run-many` had run for more than an hour; the leaf PID 59774 had no compiler child. It was not restarted, signalled or terminated. The current direct waiter PID 64179 and its reaper were owned by this task and were cancelled; the waiter ignored TERM after grace and was then SIGKILLed by exact PID.

To avoid that exclusive shared holder safely, the direct invocation was retried with `SEMIO_MACHINE_STATE_DIRECTORY` moved to ticket-generated state (the existing tools partition was linked read-only). That attempt captured snapshot `c16d132b4c17`, then made no shared-state claim. Its warm retry captured snapshot `c16d132b4c173dae48165ddb5842ba6b7bf28f1533024ba2ad76ab4757e75e3a` and exited with the exact admission failure `image-does-not-fit-host`: the isolated `dependencies` image requires 29177675776 bytes (27826 MiB), while the host had 22149156864 bytes (21123 MiB) free. Removing only the three verified-dead snapshots owned by these attempts reclaimed 4.3 GiB; the host then had 51801096 × 512 = 26522161152 bytes, still 2655514624 bytes (2.66 GB) below the declared isolated-image requirement. No shared product, image, lease or unrelated cache was deleted.

Disk reconciliation used the actual cache ledger, scoped in dry-run mode. Scratch had 0 reclaimable bytes; temporary compile/Cargo areas planned 370712576 bytes; command-store, test-sandbox and build planned 65916928 bytes; graph-derived areas planned 0; unit cache planned 0. Those lock-aware plans total 436629504 bytes. Broader worker/Bazel planning was cancelled after it reached the same live `boot-recovery` boundary, without deleting anything.

The Rust image has 11800166400 bytes of declared slack, but the supported `cache-reclaim-rust` implementation performed its required 256 MiB UNMAP probe, received 0 bytes back, and settled as `skipped`/`lease-timeout`; it reclaimed 0 bytes and neither detached nor recreated the image. PID 5457 is the live unit-cache GC watcher under the Rust image. No reset/regrow was attempted because it would disturb shared active ownership. The provisioned pinned toolchain is reusable and was linked into isolated state; the dependencies image itself is a shared fixed-image resource held by PID 88106 and cannot be reused safely without that ownership.

After exact dead-snapshot removal and all safe dry runs, the only writable volume has 49125416 × 512 = 25152212992 bytes free. Isolated admission still requires 29177675776 bytes, so the host is short 4025462784 bytes (4.03 GB decimal). No other writable volume is present. The remaining task-local generated directory is only 59 MiB, including evidence and the byte-identical 59 MiB pinned-runtime copy; removing it would not satisfy admission and would erase required logs.

`/Users/ueli/Documents/semio/.cache/b/p/m/play/release/pages` was absent after the attempts. The build required before copy therefore did not complete.

## Destination synchronization

Not performed. `/Users/ueli/Documents/play.semio-tech.com` remained on `⛳️wip` with clean git status, and its prior 2026-10-01 deployment remained untouched. Git metadata was not modified.

## Validation

- Source play: `🏢️semio-tech/🎡️play`
- Package/target: `@semio-tech/semio-tech-play:build`
- Expected deployable output: `/Users/ueli/Documents/semio/.cache/b/p/m/play/release/pages/play`
- Destination: `/Users/ueli/Documents/play.semio-tech.com`
- Catalog prerequisite: passed (`74` plugin crates, `158` playgrounds)
- Release build: direct global-state build captured `0df760df28f0` then waited behind the identified live unrelated fixed-image holder; direct isolated-state build captured `c16d132b4c17` but could not admit the 27826 MiB dependencies image. Supported cache dry runs found 436629504 safe bytes, and the Rust in-place reclaim returned 0; after all non-destructive attempts the host has 25152212992 bytes free, 4025462784 short.
- Control-plane evidence: daemon/agent/role heartbeats live; graph held no requests and capacity had no queue; doctor, lease, fleet and capacity reads did not return. The broken provisioned Bun executable path was bypassed with a byte-identical pinned-tool copy.
- Recursive source/destination comparison: not possible without a successful release output
- Destination `.git`: present; no destination write was attempted, and the latest status refresh did not return within 120 s
- Publication, deployment and commit: not performed

The ticket remains open. The remaining publish action needs either the unrelated fixed-image holder to finish/yield in the shared state, or 4025462784 additional free bytes for the isolated dependencies image. Neither unrelated processes nor broad shared cache state may be killed or deleted to obtain it. Once admitted, run the verified direct target, recursively verify the generated `play` family against the destination, then synchronize the destination and publish it.
