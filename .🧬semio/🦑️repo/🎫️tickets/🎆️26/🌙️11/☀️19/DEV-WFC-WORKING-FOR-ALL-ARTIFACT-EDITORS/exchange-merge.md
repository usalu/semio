# 🔀️ Import and export of the five wfc editors, merge with g1-m21 (24 December, 00:00)

Between 21:41 and 23:01 on 23 December, g1-m21 added import and export to all five editors: `🚪️io/🔀️exchange`, `🖼️picture` or
`🎨️raster`, leaves per format below `📥️import` and `📤️export`, `🎮️commands/📤️media` with `exportMedia`, `loadMediaRequest` and
`importMediaFile`, constants `…_IMPORT_STDIO_KINDS` and `…_EXPORT_STDIO_KINDS` in `🧬️schema/📸️snapshot`. This belongs into the
plugin. Files that both sides changed at the same time were held back by the replica here ("stale hold"), so their half is missing.

The versions of g1-m21 are in `/private/tmp/claude-501/s/853863778890/scratchpad/m21/<path as in the project>`.
Merge both sides by hand: their additions into our file. Never replace our file with theirs, they lack our work since 21:00
(tolerant pin edits, `mutation.partial`, tests). `python3 "$T/compare-with-origin.py" g1-m21 <out>` lists the differences again.

| Editor | Files to merge |
| --- | --- |
| bitmap | `Cargo.toml`, `🏅️standards/🔖️1/🦀️.rs`, `🧬️schema/📸️snapshot`, `✏️editor/{🦀️.rs,🎛️command-and-action-bridge,📝️artifact-editor,🧵️retained-commands,🧪️tests/🔬️unit}`, `✏️editor/📦️packages/🦀️rust/{Cargo.toml,🪞️mirror}`; `🚪️io/🦀️.rs` is taken over already |
| wfc2d | `✏️editor/{🦀️.rs,🧭️dispatch-and-artifact-editor,🚀️editor-assembly,🧾️command-enum-and-retained-routes}`, `🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml` |
| wfc3d | `🧬️schema/📸️snapshot` with its package (`Cargo.toml`, `🦀️.rs`), `🚪️io/🧪️tests/🔬️unit` |
| grid2d, grid3d | nothing, their half has arrived; the few differences are our newer tests |

It was written against the current framework, the frozen copy holds the state of 09:54. If the check shows names that only the newer
framework has, list them; do not rebuild them.
