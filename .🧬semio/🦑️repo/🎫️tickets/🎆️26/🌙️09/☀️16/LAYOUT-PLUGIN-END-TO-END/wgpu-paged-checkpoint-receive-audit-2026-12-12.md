# WGPU Paged Checkpoint Receive Audit

The standalone page checkpoint in `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/📄️paged-checkpoint/🦀️.rs` has no runtime use in its parent. It binds the window/document generation, revision, surface and ordered resource witness; its standalone tests cover stale frontiers, denied grants, digest refusal, split UTF-8 and cancellation.

The shared `WindowLaneResource` in the parent owns a contiguous String, reserves the entire lane on append, validates each segment and lane hash, and moves that String through `VerifiedWorldLanes` to retained-tree handoff. The handoff signature in `🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs` requires `Option<String>`. The current checkpoint is a page, not a lane or bank owner.

A bounded integration needs a per-page checkpoint in the existing marker/request/cursor sequence, a paged lane owner that accepts only verified pages and tracks ordered segment/lane digest, paid closure and exact frontier, followed by a paged verified-bank and consumer handoff. Preserve old displayed content until all candidate lanes share the current frontier. Integrating a page and flattening it into the existing String does not remove whole-lane allocation.

The contract declares 128 KiB nominal pages and a 4 MiB maximum per segment; indices start at one and UTF-8 boundaries are adjusted. The lane quote additionally caps segment count and requires exact total extent and capacity budget. Runtime integration, multi-page promotion and paged consumer handoff remain unverified. No build was run.
