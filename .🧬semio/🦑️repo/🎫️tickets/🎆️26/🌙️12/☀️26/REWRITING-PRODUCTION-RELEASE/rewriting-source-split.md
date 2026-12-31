# Rewriting source split

The held native release exceeded the editor source boundary: 59 files, 415004 bytes and 7002 active lines versus 32, 262144 and 4000. The viewer and editor support now have independent crates; window configuration, preview, rule editing and their tests remain cohesive. The command type is shared by the editor and support, and the window job remains in the editor because it owns the concrete app.

The language-neutral WASM closure test with an independent Ajv oracle passed on live files in run 20261230T162717919Z-31284-hh5vcw: editor 29 files / 222210 bytes / 3435 lines, support 25 / 151207 / 2851, viewer 8 / 46179 / 803. `repo limits` reported zero over on host tests: editor 30 files / 232839 bytes / 3611 lines, support 30 files / 3532 lines. The focused Cargo check is queued behind machine capacity; no compilation result is claimed.
