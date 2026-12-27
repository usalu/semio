# Storage audit

At 14:35 UTC on 2026-12-26 the host filesystem had 9.03 GiB free; the mounted /Volumes/semio-store had 34.22 GiB free. The latter is a potential separate build volume, but no supported repository routing or available admission has been established. It contains fleet handoffs, rescue directories and active-looking temporary fetches; preserve its contents.

`repo cache status` reports the dependencies image uses 3.74 GiB internally while its host allocation is 16.33 GiB, with 12.59 GiB described as host-level reclaimable when idle. Products has 461.20 MiB similarly reclaimable. These are potential allocations, not guaranteed freed bytes: image ownership and idle checks apply. The read-only `repo cache gc --idle --dry-run --reclaim=16GiB --within=20` reported 28.8 MiB stale compiler hashes, protected an active compiler lane and declined the maintenance phase for insufficient capacity. No safe 8 GiB collection was established.

The fleet workers report listed g1-m02 and g1-m11 ready with 24.95 and 29.67 GiB free respectively, but their fleet-host stages are held for unsettled macOS grants; g1-m21 was similarly held. g1-m07 withheld cargo and run. The report was incomplete, so no immediately dispatchable worker was established.

A read-only filesystem walk reported 51.66 GiB summed allocated blocks and 1,094,609 entries under /private/tmp/claude-501/flowapp, and 26.42 GiB and 978,287 entries under formsapp. Each had a latest observed mtime of 14:33:39 UTC today. Their .exit and .attempts files document a failed attempt on December 19 but do not establish present inactivity. The walk can cross mounted directories, count hard links repeatedly and count APFS shared blocks, so those figures are not measurements of reclaimable disk. Preserve both copies and their nested caches pending owner and mount/clone custody checks. forms-site-proof and s had 86.9 and 198.1 MiB respectively by the same accounting.

No file or cache was deleted.

## Follow-up at 14:47 UTC

Host allocated blocks for the dependency, products and tools image files were 16.33, 3.60 and 0.93 GiB respectively; the dependency image was modified at 14:44 UTC. The owner-managed idle collection had failed, so these images are not safe manual deletion candidates. Deep cache status reported source snapshots at least 55.21 GiB by its own accounting and fleet-state about 5.7 GiB retained by fleet. Clone sharing means snapshot size does not establish host reclaim. The supported `repo cache gc --dry-run --area=source-snapshots --reclaim=8GiB --language=en` selected zero entries and zero bytes. No safe 3–8 GiB reclaim was established.

## Follow-up at 16:05 UTC

`/Volumes/semio-store` reported 44,710,686,720 available bytes on filesystem type 2, separate from the host filesystem type 26 with 6,196,228,096 bytes available. Earlier mount evidence identifies it as fleet NFS; it is not established local compiler capacity. Machine-state routing recognizes `SEMIO_MACHINE_STATE_DIRECTORY`, but no supported migration or compiler admission onto this volume was established. Dependency image reports 13.14 GiB theoretically host-reclaimable, but prior targeted idle dry run declined maintenance capacity and does not prove eligibility. No build, cleanup or mount change was made.

## Per-run routing review

`SEMIO_MACHINE_STATE_DIRECTORY` routes machine state broadly; it is not a products-only per-run store. Darwin Rust partition placement is constrained to `$HOME/.sr/<state-hash>/m/r` by `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🧬️placement.json`. `SEMIO_LAND_CACHE` selects the checkout-snapshot short base rather than an admitted products store. Lane birth applies measured host free bytes, watermark, reserve and learned need (`🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts`); `--minimum-lane-free` is a minimum, not an admission bypass. No supported per-run products/operation relocation plus NFS-specific admission was established, so no command is proposed. No build was started.


### Release backend and sealed graph recovery

No independently supported current-source closure route was established by choosing `--tool=nx` or `--tool=bazel`. The `repo run --help` contract describes tool selection as the build implementation and the graph as coming from the source snapshot regardless of execution source; Bazel consumes the same selected task closure. Its `🔧️tools/🏗️bazel/📜️script.ts:915` explicitly takes a `BuildGraphV1` and calls `requireLiveBuildGraphV1` before backend planning. Choosing a backend therefore does not remove graph admission. `--exclude-dependencies` is explicitly owner-only and is not equivalent to the required complete product closure. The selected-source graph fast path in `⌨️cli/🧭️repo-cli/🏃️script-runtime/selected_source.rs:21–27` requires `dry_run`, and its runtime caller serves a printed plan; the current and pinned task graph routes in `🏃️script-runtime/🦀️.rs:692–742` are query routes. `--snapshot=last|digest` selects a held source snapshot, not an already sealed executable task graph, and cannot prove that an older cut equals current source. No build was started.


### Replica cut freshness during fleet recovery

At 18:25:31 UTC on g1-m22, `repo replica status --local` reported ready PID 23215 and a 574 ms heartbeat, yet `.cache/f/replica-cut.json` and `.cache/f/replica-status.json` both had wallMs 1798309280176, age 250.9 seconds. The daemon updates both records after its main loop step (`🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs:609–642`); the bounded lock health is renewed by an independent thread at lines 271–276. Thus heartbeat readiness does not prove that the applied-cut publisher has advanced. The cut publisher silently refuses I/O failures or bounds violations (`🏃️daemon/🩺️report/🦀️.rs:131–148`); simultaneous stale status suggests the main loop has not reached that reporting point, but is not proof of the particular blocking step. The policy requires a fresh cut and the CLI exposes no manual cut refresh. `repo replica run --handover` is a mutating daemon replacement, not attempted. The cut must remain rejected until its owning daemon publishes a fresh applied record; do not restamp the old cursor file.


### Pre-runtime capacity parking

At 19:05:16 UTC the sole observed native-door parked record was `/Users/ueli/Library/Caches/semio/host-capacity/parked/01798311467380-91667.json` for live PID 91667, arrivedAtMs 1798311467380. This separate native queue is before runtime startup and is not the regular capacity-waiter row. `⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/📂️ledger/🦀️.rs` counts only queue records whose PID and requester identities are live. `🅿️parking/🦀️.rs:76–80` computes room as eight minus that live runtime waiter count; with no parked ticket ahead, this request advances only when fewer than eight live runtime waiters remain. Thirteen raw queue files were observed, but raw file count is not authoritative. `repo capacity status` and `repo scheduler status` expose the runtime/scheduler stages; the supported `scheduler prioritize` applies to scheduler jobs or already queued memory requests, not this earlier parked ticket. No per-run prioritization of the parked stage was found. No queue state was changed.


### Explicit parent capacity grant

The documented `repo capacity run --memory=<MB> -- repo run …` is a distinct request, not a way to move the existing parked PID. Native parking excludes `capacity` and skips a child `run` carrying an inherited grant or handover environment (`⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/🦀️.rs:113–122`). The capacity request enters its ordinary scheduler and admission queue before launching its child. Native child admission checks that the parent grant is held and uses a fenced inherited booking or its holder’s carried plan (`📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:179–207,256–257`); the environment string alone is not proof of a real grant. Native supervisor recognizes a same-repo child specially when the child is an absolute `repo` path canonicalizing to the running executable (`supervisor.rs:104–121`); other child paths must pass their own admission or use fallback. A new request retains its own queue position and explicit reservation must reflect the work, so no promise that it runs sooner or that a guessed size is suitable. No request was submitted.

At 19:49 UTC the host had 11.02 GiB free. A bounded cache dry run ran out of its collection window before scanning source snapshots. The idle-mode dry run then declined its maintenance reservation because of an earlier request (`20261226T194836551Z-44944-m9slgs`, `20261226T194933978Z-59732-7qzdoq`). Neither run established eligible reclaimable space. No files were removed.
