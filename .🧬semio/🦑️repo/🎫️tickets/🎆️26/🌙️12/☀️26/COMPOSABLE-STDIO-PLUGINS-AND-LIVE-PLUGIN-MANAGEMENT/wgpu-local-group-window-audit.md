# WGPU local Marketplace group window

`Shell/.../🚶️session/⚙️settings-and-dock-persistence/🦀️.rs:345–378` constructs a sorted set of local tags and materializes every group with `window: None`. Hub groups in the same function (325–340) read a section-specific `TreeWindowScheduler` key, clamp its offset, materialize at most `min(rows, MARKETPLACE_WINDOW_NODE_BUDGET)` rows and publish standard row extent, total and offset. The same section-level mechanism works for local `framework.marketplace.groups` with its own `{FRAMEWORK_MARKETPLACE_TAB_ID}/framework.marketplace.groups` key, preserving current tag ordering, action arguments and availability rules.

Reuse `Shell/🧪️tests/🖥️wgpu-display-conflicts-marketplace/🦀️.rs:452–476`, mounted by `🎯️targets/🧊️wgpu/🌲️shell-tests-chrome-5/🦀️.rs`, which reports a window then checks section total, first/last offset, bounded materialized rows and retained record projection. Extend it with many distinct group tags and check first/last group action identities and enabled states. `MARKETPLACE_WINDOW_NODE_BUDGET` is `TREE_WINDOW_BODY_NODE_BUDGET - 1` (`session/🔖️identity-and-types/🦀️.rs:27`); it is applied per existing section and does not itself prove a combined panel-wide bound.

Read-only inspection; no build or runtime changes.
