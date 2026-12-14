# BIM progress and development speed

December 12, 2026 at 1:26 p.m. Pacific.

## Implementation and verification

The private House IFC4 writer candidate stages all 30 wall hosts and 35 authored openings, followed by the first wall-sweep axis and its four rectangle corners. This work connects the writer's opening-section receipt to the authored sweep run, keeps the proved geometry across paid turns, and distinguishes reused point IDs from newly appended rows. The solid and member path is still in progress. The production IFC4 editor path still rejects original exports containing walls or openings.

The current candidate is `house-bcf-first-wall-sweep-corners`, inventory `62fb354ab17d17252804a4ca0ca458c281e7e35477e8063f22a6d6f762b4a4b5`. Guarded inspection verified 190 paths in `20261212T212410891Z-39044-js8wjr`. The collision audit parsed 175 Rust files and found zero unconditional method collisions in `20261212T212410888Z-39043-1kokha`. The new Rust fixture covers zero-item admission, single-item turns, the shared #468 corner, the exact new corner IDs, replay, and retirement. It still needs compilation and execution.

IfcOpenShell independently checked both retained exact House exports. The section fixture verified both ordered contours and rejected a reversed contour in `20261212T212439510Z-39480-7gidg2`. The member fixture verified the four split runs, sweep member GUIDs, placements, shape links, and property sets. It rejected a relation pointing to another run in `20261212T212604545Z-40830-2m5whx`. These captures establish expected output for the new source-backed tests.

## Remaining work and timing

The next source checkpoint is the original writer's closed contour, IFC profile, and extrusion through #1729. After that come the sweep representation, member, properties, and deferred links, then production integration and a full paid cold House run. Final acceptance also needs a fresh hosted House run with all six downloads, Office, edited Demo persistence and camera/archive checks, same-run BCF selection backed by the IFC GUID, registered Stdio runtime, and native WGPU House navigation and reopen.

The earliest reliable finish estimate will follow the first clean build of the exact source cut and a timed mounted sweep. The current fleet has no ready workers, so there is no verified completion date. Lightweight verification continues locally and the contour implementation and read-only audits run in parallel. Historical native and browser cuts are held through 3:10 p.m. Pacific.

## Capacity, convergence, and memory

The 1:21 p.m. Pacific fleet census returned zero ready, two working, seven silent, nine offline, and one absent. This Mac previously measured about 1.6 GB available against a 14.5 GB admission floor. I have kept heavy builds and browsers out of the local workload. Two earlier Terra High agents reached usage limits. I started a separate Terra High contour task, reused the Terra Low source auditor, and started a Terra Low capacity check. The local checkout still reports retired origin g1-m15. The private candidates check predecessor hashes, and no live source or replica daemon changes were made for this work.

The captured macOS pause followed recursive UI contract execution that reached 388 descendants and 23.5 GiB. A private guard and regression fixture were verified earlier. Fleet rollout and an automated pressure-and-recovery test still need verification. The local exact sampler workaround restored direct capacity visibility while the installed capacity command has an incompatible export.

## Long-term improvements

1. Admit work against measured peak memory, disk, and CPU for the full descendant tree. Share a concurrency grant across nested repo calls, deduplicate identical work by immutable input and target, and pause admission when pressure or swap growth crosses thresholds. Exercise the guard with a pressure-and-recovery regression on the 16 GiB machines.
2. Run fleet upgrades through a canary that must prove replica catch-up, tool version, credential access, and real job admission. Record the running build and the exact reason for any refusal. Give the supervisor a bounded recovery path for failed upgrades.
3. Build from verified immutable source cuts, cache outputs by toolchain and dependency closure, and publish source identity and resource timings with each run. Give retained artifacts leases and reclaim only outputs with expired ownership. Run fast syntax, schema, and fixture checks locally while a healthy worker handles compilation and browser acceptance.
4. Exercise every exporter transition under the production 64-unit schedule, including cancellation, replay, and a denied turn. Use a single portable acceptance manifest for the six House outputs and the BCF round trip, with the exact emitted IFC as the selection oracle. Track build, export, and runtime phases independently so agents can work from precise failures and measured durations.

[First sweep origin evidence](./bim-first-wall-sweep-origin-2118.md) · [Receiver audit](./wall-sweep-corners-receiver-audit.md) · [Section oracle](./verify-wall-sweep-section.py) · [Member oracle](./verify-wall-sweep-member.py) · [Earlier report](./bim-progress-and-development-speed-1948.md)

## 1:32 p.m. Pacific update

The newest private candidate is `house-bcf-first-wall-sweep-solid-shape`, inventory `f68973364a92826aa0d391ad8a1e1439a56dc897fcd781d7cc3c389eeda42daf`. It adds the ordered closed contour #1727, profile #1728, extrusion #1729, shape #1730, and definition #1731 to the source-backed House fixture. It reuses the existing paid graph donors, binds each step to the same writer and source, and checks deny, replay, and controlled retirement. The intermediate profile cut `house-bcf-first-wall-sweep-profile` has digest `ee16f962781ee02ac04c07b105ba72d351e83caf9bcce07990d8f3d0fad3e9bb`. Guarded inspection of the newest cut checked 190 paths in `20261212T213144560Z-44524-hje5k6`. The collision audit parsed 175 Rust files and found zero unconditional method collisions in `20261212T213144549Z-44523-bvksml`. The staged fixture still needs to compile and run.

The next source checkpoint is the first member's placement and authored entity, followed by its properties and deferred links. The 1:31 p.m. fleet census reported zero ready, one working in repo-MCP setup, eight silent, nine offline, and one absent. The requested execution scope used native lightweight fallback when the contour agent's handoff yielded an audit. I implemented the contour and shape locally using the separate audits.

Current shared source has native ancestry checks that skip the active producer and reject indirect cycles. The UI-contract generate entry now writes the TypeScript projection directly, while the historical private fail-closed marker is absent from the current entry. The exact deployed launcher and normal generation route need a bounded real-process smoke with an owner-side trace before the memory fix can be called deployed. The Mac remains on retired g1-m15 and the latest fleet state lists it offline.
