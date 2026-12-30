# DWG window-transient publication lanes

DWG command work writes its encoded canvas session through `EphemeralEmit.window_transient`, but its writing and viewing command contracts declared the app-wide `Transient` lane. The framework rejects a non-empty window-transient write when that lane is absent, so ordinary canvas and side-panel actions could not publish their local session. Both contract lists now declare `WindowTransient`; artifact, interaction and host-effect declarations stay unchanged. AC1018 and AC1024 use the same editor macro and command contracts.

The portable Rust harness compiles the production 83-command catalogue and the actual framework window-transient admission expression with structural type stubs. All 83 declare the correct lane; eight representative document and view classifications match SQLite, and the gate accepts the new declaration while rejecting the former app-wide declaration. The existing portable window scope and tool catalogue checks pass, and the changed command and test files parse. No native build was attempted for this change, to avoid the occupied compiler lane; the previous native results in `dwg-current.md` predate this change.

## Files

- [DWG commands and publication contracts](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs)
- [Native lane regression](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🦀️.rs)
- [Lane fixture](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/lanes.json)
- [Portable lane regression](dwg-lanes-check.py)
