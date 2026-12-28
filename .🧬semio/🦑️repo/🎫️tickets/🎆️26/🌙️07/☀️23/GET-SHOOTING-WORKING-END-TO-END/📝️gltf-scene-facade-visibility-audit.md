# glTF scene assembly facade visibility audit

The downstream model facade mounts `🚪️io/🎬️scene-assembly/🦀️.rs`, while its import and data URI owners are in the separate model-schema and model-snapshot crates. The bounded live source audit found these cross-crate visibility issues, reported to the owner and since corrected in live:

- `🚪️io/🎬️scene-assembly/📦️package/🦀️.rs:7` uses `read_gltf_document` and `read_glb_document`, defined in `🚪️io/📥️import/🦀️.rs:63,164` and re-exported by the model-schema facade.
- `🚪️io/🎬️scene-assembly/📦️package/🦀️.rs:6,144` uses `decode_data_uri_at_most`, defined in `🚪️io/📡️data-uri/🦀️.rs:130`; its returned `DataUriLimitError` is defined at line 124.

All four declarations were initially `pub(super)` and are now `pub` (live verification run `20261228T160040541Z-90734-2m3t4i`). Other inspected imports and relative module paths showed no additional concrete mismatch. This was source inspection only; no build was started by this audit. Paths above are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`.
