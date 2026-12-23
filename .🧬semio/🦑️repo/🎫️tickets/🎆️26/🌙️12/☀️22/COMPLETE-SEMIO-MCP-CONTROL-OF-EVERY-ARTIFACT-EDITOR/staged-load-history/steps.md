# Staged: loading a document keeps the previous one (option B)

Apply in order. `paths.json` maps repo path to the staged file, `base.json` holds the sha256 of the frozen-copy base (`null` = new file).
Apply with `python3 apply.py <step> --check`, then `python3 apply.py <step>`: it three-way merges each file (`base/`, live, staged) and writes nothing when one file of the step conflicts.

## Step 1: the `load` history transition (codec, fold no-op, payload validator, ops text, db, TS twin, fixtures)
Oracles: Python (`🧪️history-transition/🐍️.py`), Ajv (TS `🧪️history-load`).
```
cargo test -p semio-framework-replication-history-tests
cargo test -p semio-os-history-record-decode-tests retained_history_transition
cargo check -p semio-os-store-text-io -p semio-os-kernel
python3 -I "🧰️framework/🔨️modules/📡️replication/🧪️tests/🧪️history-transition/🐍️.py"
```
TS: vitest on `🧰️framework/🔨️modules/📡️replication` (22 tests passed in a scratch copy).
The new base64 dependency changes `Cargo.lock`: build without `--locked` once.

Files:
- `mod` 🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs → `a85da401d9131044669fa8906fc9b437eada97a8`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📤️wire/🦀️.rs → `acf429c62bd402b98d220c2ba6658cbe2e706a43`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs → `a2236eb32c6e54d139b429cf98070e6df9780dfb`
- `new` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📥️load/🧬️schema/🔣️.json → `96576e1550adcaa2f2e25cd13da8d2d2401e8eb1`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs → `76fd7100d1c5cec4db411966862526df91891cd5`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs → `10d461a5a16e984ebe877aecf67f327c0b7086d4`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🧪️tests/🥣️companion/🔬️unit/🦀️.rs → `1d7e4b8a803599437924e5933abdcfeed4143a78`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🧪️tests/🧫️fixtures/🧫️history-load/🔣️.json → `030282af435e223c58d92ce478a23ccd890cf598`
- `mod` 🧰️framework/🔨️modules/📡️replication/🔗️causal/🧪️tests/🧫️fixtures/🧫️history-transition/🔣️.json → `bb08f108dda38cafb7cb1db5402ac83191372ddb`
- `mod` 🧰️framework/🔨️modules/📡️replication/🟦️.ts → `723b77554a94a314b9fae0f5473bbaa472110001`
- `mod` 🧰️framework/🔨️modules/📡️replication/🧪️tests/🧪️history-load/🟦️.ts → `c6371b223aa1863eee5a68063987fe78232f5fd4`
- `mod` 🧰️framework/🔨️modules/📡️replication/🧪️tests/🧪️history-transition/🐍️.py → `c9b15cceddd0fb17b2917ae5a2b3af71b61c0804`
- `mod` 🧰️framework/🔨️modules/📡️replication/🧪️tests/🧪️history-transition/🟦️.ts → `6341a4ea47eb9f83a3253061cb0fe83af79fb7ab`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📜️ops-header-lines/🦀️.rs → `5b77f11c11780935e83f6d77201c040fcb990204`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🔁️replay-ops-and-document-parsing/🦀️.rs → `e4e50b7eba1996eb21cf1de8b2605c8171f961df`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs → `297dcf682c53388dff0d494d3e8d5e66211b08ae`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📦️packages/🦀️rust/Cargo.toml → `006022b35afc7e816dcc8bfdb5e8eea6b59c79e5`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🦀️.rs → `5c965a7024386888dd7df68ceb6a67d982d33d39`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧪️tests/🟦️.ts → `31401c064af86112bddd486c9637424a82cb8cca`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧪️tests/🧫️fixtures/🔣️.json → `5a7e99d7cc76bbc811cace01a3db03e230020386`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧬️schema/🔣️.json → `05407b870a3e2eafbbd0ea2943d5381531d052b3`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs → `34cf90c4401f9b57e135f74dce0e3c2805689727`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec/📚️archive-and-pack-codecs/🦀️.rs → `5cea6425d09ccf85a34ee6f2b5959761b94e8670`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs → `2eacaf5a5760c8870183738cbdc69b38866a5796`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs → `0c93feac1266246d2334caaaa53b798c3322685e`

## Step 2: keeping and restoring the replaced document (store)
Oracles: independent Python model (generates the language-agnostic `🔣️.json`), flate2 inflates the kept bytes.
```
cargo test -p semio-os-store-tests-03 --test kept-document
python3 -I "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/🧪️tests/📥️kept-document/🐍️.py"
```

Files:
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📥️kept-document/🦀️.rs → `635af04226949d2b97cc95f7e992c1ea7ba35cd8`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🦀️.rs → `08cfc7c738c55eb463418c989381b79fc5051489`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/Cargo.toml → `1677ba06dc68cde7bec63552caf69c85455f206e`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/🧪️tests/📥️kept-document/🐍️.py → `024c791418e00ae60c1bbed9e11bd5c16d1c9430`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/🧪️tests/📥️kept-document/🔣️.json → `287f5232ae8bd5c947e63c809177ad25c47ad9ad`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/🧪️tests/📥️kept-document/🦀️.rs → `1d3c70c1fdeeed42fac8ea6d5d7657dfc8990ced`

## Step 3: plugin SDK and hosts (needs steps 1 and 2)
Every load leaving an instance keeps the replaced archive; undo/redo publish the restored archive (`spr` empty); hosts expand it.
`document_archive` moved from the members crate to `ChildComposition` (members depends on command routes).
```
cargo test -p semio-plugin-tests-11-2 a_whole_document_load_is_one_undoable_step
cargo check -p semio-plugin-instance-children -p semio-plugin-instance-typed-ops -p semio-plugin-instance-members
cargo test -p semio-plugin-tests-14-2
cargo test -p semio-s-artifact-remodel-remodeling --test editor shared_picker_switches_load_distinct_snapshots
cargo test -p semio-s-artifact-remodel-remodeling --test editor shared_picker_switches_load_distinct_snapshots
```
Also build the wgpu renderer crate (not run). The React shell change and the TS twins typecheck: `tsc` strict through the compiler API with the staged files overlaid, 0 diagnostics.

A load refuses with a typed fault instead of panicking when the export of the current document suspends inside the publication step (`document.load.history-suspended`). Effects that are no document load pass the load keeper untouched.

Changed expectations in existing tests:
- remodel `set-active-example` unit test: `can_undo` is true after picking an example, because the load is now the one undo step.

Files:
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs → `2c4323e462977e12055b5f16c0ba15a1e20b2e02`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts → `6a3edf268a91662026f3c1e05905376ddf59f1e3`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/📥️document-load-undo/🔣️.json → `ee072dc9d36007b68a8edfb0db39b475143bda17`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/📥️document-load-undo/🦀️.rs → `b214692d7a26f7ab06205e606c94273efa38a4a6`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/🦀️.rs → `0074a8e0b0763b12f072d9d632ffd60d25d8fee6`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📥️staging/🧵️instance-root/🦀️.rs → `8c14d7ae4bb7ba4f1a3ab7a82926f0a4cf97b061`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/📥️staging/📨️dispatch/🦀️.rs → `3955cf16f52bee408959eb992ed238775b819d94`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs → `2f3f95bccf134544f34975fe0b85b35fdaff1660`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs → `9139a4ec3ea24d0d795901672288295f427dc024`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs → `a1de1078a403383d8c9c2f3d74762e81239b9cc4`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs → `b39815a2a2bf8c941c7dfcded32b4c515695b986`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs → `4be3c939aa19e325b4a76627d09dc468af745961`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs → `be11404ee9cbfd5398364d73a5d4ed0e2c3cc54e`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs → `91bf314045c32f6f1b6c9c6ac69fe8f5e224995d`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🎞️media-transfer/🦀️.rs → `9440b4a99071d0e4cca8f9b746b2ec2dc8efacb7`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs → `ba903bc77a24221523a7e16844c4ea305224077e`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/🦀️.rs → `1b5ec79fab6d51d076eee203aabbf650d9594de7`
- `mod` ✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎬️set-active-example/🧪️tests/🔬️unit/🦀️.rs → `56ccaf3c3630bca49256dc93ed990e554deff634`

## Step 4: MCP `history_undo`/`history_redo` load the restored document (needs step 3)
`history_get` already lists the record as a `load` transition. The new law (fixture `history-load.json`) keeps and restores a probe document on disk and reads it through the workspace history; the guest-side replay of `history_undo` has no test without a live guest.
```
cargo test -p semio-os-mcp --lib checkpoints_from_before_a_load_return_with_the_undone_load
cargo test -p semio-os-mcp --lib checkpoints_from_before_a_load_return_with_the_undone_load
cargo test -p semio-os-mcp --lib
```

Files:
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs → `8d6030c69b61b98240be77cd72244ec32e8bd2cd`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs → `e2537aaf4617f67ff1c204e0d5074cf002724708`
- `mod` 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs → `87742dcf2e0703ef7d4947e732a0475922b9f5dc`
- `new` 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/history-load.json → `3b53694a93653c43297affd354e096566b9f25a4`
