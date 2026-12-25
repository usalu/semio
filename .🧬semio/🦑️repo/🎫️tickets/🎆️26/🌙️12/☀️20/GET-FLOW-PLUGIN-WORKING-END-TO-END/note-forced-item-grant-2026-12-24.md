# 🪫️ Flow host forces one retained item without checking that one is left (2026-12-24)

Note from the raster ticket (`RASTER-PLUGIN-END-TO-END`); nothing of flow was changed. `RetainedCloneGrant{maximum_items:1,..grant}` gives a child an item even when the caller has none left; posting it then fails as `job child receipt exceeds original remaining retained grant` or `original lifecycle child receipt differs from its whole producer receipt`. The same kind of forced item in `plugin_effect_turn` is the presumed cause of the raster editor failing to load in the browser. Each place checks `should_yield` only; the fix there is to yield when `cx.retained_grant().maximum_items == 0`.

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🦀️.rs:57` (and the three lines below), `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️preview/🦀️.rs:82`, `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/🦀️.rs:634`: flow host evaluation, preview and copy check `should_yield` but no item. Flow is being worked on.

Also found, puzzle (not flow): the import turns take `maximum_items.max(1)`.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🎬️action/📥️import-snapshot-work/🦀️.rs:192`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📥️import-snapshot-work/🦀️.rs:30`: puzzle import turns take at least one unit.
