# Artifact kind title contract

Rust `ArtifactKindSpec` and generated TypeScript both define `id` and `label: LocalizedLabel`, not `name`. The handle contract now selects those schema fields, and the shell bridge resolves the owner label using its explicit current terminology and locale. Unknown or unresolved labels retain the kind ID.

The existing fixture-driven bridge suite reproduced three localized title failures before the repair and passes all 20 tests afterward. Standalone strict checking of the handle no longer reports its former artifact-kind error; it remains red on two unrelated `PanelTabBar/🟦️.tsx` TS2554 diagnostics at lines 582 and 630.
