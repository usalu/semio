# 🧪️ Answers to `generation3d-next/TESTS-A.md` (2D points)

By reading, plus `apply-all.sh --check` (116 patches, passed) and the Python fixture codec on scratch copies. No cargo, no `repo run`, no test run. Live sources untouched; stack A was not yet applied when this was written.

## 1. Right after applying: commands, in order (repo root)

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
S="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio"
sh "$T/generation3d-next/apply-all.sh"

# a. a1 deletes this file; Apple patch without -E leaves it empty
f="🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/🧪️tests/🦀️rectangle.rs"; [ -s "$f" ] || rm -f "$f"

# b. locks (the drawing import crate adds resvg: network). bridge-crates.py only if a crate of another machine is missing
"$T/refresh-locks.sh" 30

# c. record spec: print (compiles), then write it with the authored annotations moved to the new record numbers
mkdir -p "$T/🗑️generated"
SEMIO_RECORD_SPEC_WRITE=1 repo cargo --store=shared --configuration=prototype -- test --manifest-path "$PWD/$S/Cargo.toml" -p semio-s-artifact-stdio-semio --test record_spec_law -- --nocapture > "$T/🗑️generated/record-spec.log" 2>&1
python3 "$T/generation2d-next/regen-drawing-fixtures.py" record-spec "$T/🗑️generated/record-spec.log"

# d. both .pack.semio files (needs c; no cargo)
python3 "$T/generation2d-next/regen-drawing-fixtures.py" packs

# e. prove c (the law must now pass without the variable; the job runner is fine here)
python3 "$T/one-local-cargo.py" test "$S" -p semio-s-artifact-stdio-semio --test record_spec_law

# f. descriptors (wasm builds): brep, list, bim translations, draw manifest (readScene), generation2d/3d in the procedural component
repo run workspace:components --output=stream -- describe flow-extension-bim flow-extension-brep flow-extension-draw flow-extension-list procedural --profile prototype

# g. browser only, no native test reads it: canvas wasm
repo run semio-framework-os-flow-browser-package:wasm --configuration=prototype
repo run @semio-tech/framework-os-node-graph-rs:wasm --configuration=prototype
```

- Run c while the job runner is idle. The variable and target name are in the source and `Cargo.toml`; that `repo cargo` passes the variable to the test binary is assumed. If not, the script says it found no `RECORD-SPEC|` line.
- Do c–e before T14 and the drawing crates, f before the extension descriptor tests (T5, T6, T12, T26).
- `packs` reproduces today's two committed packs byte for byte; `record-spec` reproduces today's spec from a simulated log. `packs --check` writes nothing.
- SQLite size fixtures: no generator and nothing to do. Patch 01 already moves `schemaBytes` by the 12 bytes of `paint TEXT, ` (6189→6201, 6458→6470, 6206→6218).
- Every other fixture of the stack is hand-written; no other write/bless variable was found for them.
- `describe` writing the live descriptor pairs is taken from `browser-batch-reuse-audit.md` and `browser-fleet-prerequisites.md`, not run. The `:package` targets only publish packages.

## 2. `📤️svg-file` tests: expected to pass, nothing changed
3D's reason is `14-notes.md`: "export must receive pages first". It does not hold for these 2 tests. Neither runs the work. Checked against post-stack code:
- `export_command_offers_exactly_the_contract_formats`: the 4 `EXPORT_FORMATS` rows equal `🔣️.json` (id, kind, mime, file name, en, de); `format` is required with default `svg`; command labels and `mod+shift+e` are registered.
- `export_rides_the_bounded_retained_route_without_a_media_port`: document-IO ids are `["exportDocument"]`, it is in the bounded ids, its publication row is `[HostOnly]`, and its first-step proof exists.

The law that did need pages (`committed_demo_history_exports_current_svg_bytes`) is adapted by 14e. The warning in `TESTS-A.md` can be dropped.

## 3. `rectangle.rs`: deleted by a1
The unmounted test `source_read_is_funded_and_retains_its_exact_styled_rectangle_after_prune`:

| Behaviour | Covered by |
|---|---|
| read reaches the styled rectangle | `pack_read_reaches_the_portable_stroked_rectangle_and_refuses_the_rest` (same wire as the store's projection) |
| allocation = receipt on admit and step | `assert_unsupported` (moved test) |
| too small a grant makes no progress and no work | was not covered; **added** to `assert_unsupported` |
| a read errors after the store changes; `take_view` handback, also after prune | **nothing lost**: `DrawingPackRead` has no store binding and no `take_view`; the view is copied by value |
| view `transform`, `opacity` | `RectangleView` has no such fields |
| allocation receipts on the `Ready` path | **lost**; same code line pays both outcomes |

## Text `EffectBank` claim: real, fixed in a1
`text_read_hands_back_original_lease_and_rejects_stale_store` would fail twice over:
1. The second `bank.run` panics ("original Work verdict must be inspected"), and the 1-item wallet is spent after the first `post`. Now `take_admitted()` after each run and a 16-item wallet.
2. Not in the claim: it asserted `stale.next_demand(..).is_err()` for a foreign and a moved store, but `DrawingTextRead::next_demand` ignores the store. The refusal is in `take_source`; the two assertions now call that.

## Also changed
`99-remove-readtext.patch` deletes that text test and trims `scene-read/🧪️tests/🦀️.rs`, so the new a1 made it reject. Its two hunks for these files are regenerated (the moved test stays). It applies with `-F0 -E` after the stack.
