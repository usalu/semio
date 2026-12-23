# Precompile review: held values, peer overlay (framework side)

Read-only review by search and reading; nothing was compiled or run.

## Fixed
Nothing. No definite compile error found.

## Checked
- `📨️emission`: `ProvisionalChildLeaf` derives resolve (same imports as `ChildEmit`); `ExtensionInvocation::response_action: Option<String>`: the literals seen pass `Some`, the reader `⏲️tasks/🔗️extension-continuation` matches the option.
- `🔌️plugin/🦀️.rs`: `ProvisionalChildLeaf` re-export; `semio-plugin-decl-emission` already a dependency.
- `🛠️tool-machine`: `PressLeaf::child`, `provisional_values` chain and borrows.
- `artifact-view`: `ArtifactPendingView::new` signature unchanged, only one construction and one caller (render `🪟️projections`).
- `artifact-app-trait`, `artifact-editor-trait`, `editor-app`: `peer_overlay_fingerprint` has a default, `PresencePeersView` is imported, the editor adapter forwards; no implementor needs a new member.
- render `🪟️projections`: `PresencePeersView::new(presence_store.peers_root().as_ref())` types and borrows.

## Uncertain
- `provisional_values` now also carries child leaves. Generation2d/3d `*_provisional_snapshot` skip values that are not their mutation, but return `Some(committed clone)` instead of `None` when only child leaves are present.
- The other new re-exports in `🔌️plugin/🦀️.rs` (canvas manifest, streamed natural decode, extension claims) belong to other work; only their definitions were located, not the `app` module path that exports them.
