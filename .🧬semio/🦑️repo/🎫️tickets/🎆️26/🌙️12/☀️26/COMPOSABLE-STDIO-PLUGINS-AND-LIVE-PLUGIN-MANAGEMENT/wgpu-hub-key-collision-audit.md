# WGPU Hub Marketplace key collision

Hub plugin IDs `groups` and `actions` produce row IDs `framework.marketplace.hub.groups` and `framework.marketplace.hub.actions`, identical to the corresponding group and actions section IDs (`settings-and-dock-persistence/🦀️.rs`). `PanelProjection::key` (`🔲️windows/🧾️panel-records/🦀️.rs:33–37,400,467`) prefixes only the surface, so section and row receive the same retained key despite distinct parents. Graph validation checks sibling key duplication, so separate parents do not necessarily trigger a validation failure; window scheduler, focus/hit and accessibility addressing nevertheless reuse the same key. Put Hub plugin rows and structural sections in disjoint authored namespaces while retaining original plugin ID in action targets; update mounted smoke selectors.

Use the existing `Shell/🧪️tests/🖥️wgpu-display-conflicts-marketplace/🦀️.rs` panel projection and accessibility helpers to assert distinct section, row, scheduler and row-action identities for legal plugin IDs `groups` and `actions`.

Read-only inspection; no build or runtime changes.
