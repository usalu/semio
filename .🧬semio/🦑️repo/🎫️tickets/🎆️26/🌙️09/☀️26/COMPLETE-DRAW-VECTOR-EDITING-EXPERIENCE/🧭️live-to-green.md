# 🧭️ Live tree back to green (draw guest closure), 2026-12-24

Prepared by reading; no cargo was run. Closure: hub lock, `semio-hub-draw-component` (1,071 packages live, 911 in the base; the 160 extra are stdio crates the live tree's draw pulls in for its new import and export formats).

## State
- 68 crates differ from the base in 142 files. The base is older: it is what builds the page.
- 131 of the 142 files are byte-size identical on g1-m07, g1-m18, g1-server, g1-m15, g1-m20 and g1-m01: the live side is what the fleet has, so it is newer work that has replicated, not a half-arrived copy. Authors are not recorded in files; there is no claim on any of them.
- Name checks on the live tree find nothing new: `before-cut.py` (mounted files, manifests, undefined functions) and an import check (every `use semio_x::name` against what the crate exports, compared with the base). Signatures, trait methods, enum arms and struct fields can only be settled by the compiler.

## Repaired now
- `🔌️plugin/🦀️.rs`: re-exports `serializer_io_entry_of` and `deserializer_io_entry_of` were missing here and present on all six origins; stdio's semio leaves import them. Taken from g1-server (backup `🗃️backup-dec24/retained-tree/plugin-lib.rs`).

## Open, listed
| File | Difference | Verdict |
|---|---|---|
| `🏙️bim/…/🚪️io/📤️export/{🔋️energy,🧊️gltf}/📦️packages/🦀️rust/Cargo.toml` | absent here and on nine origins (sources exist) | bim's split is half done (blocker reported, note in the bim ticket). Only dev-dependencies of test crates outside the hub graph: the playground's hub preparation at 01:01 passed with both absent |
| `🔌️plugin/🪟️window/🫧️transient/🦀️.rs`, `…/📬️typed-operation-unit/🦀️.rs` | g1-m15 alone adds `withdraw_overtaken` | unfinished work of g1-m15's author; nothing here calls it: leave |
| `🗄️stdio/📇️registry/🧬️contract/🚚️carrier` | here has `bounded_nesting` + `🪆️nesting/`, others not | ours is ahead: leave |
| stdio `jpg` and `dxf` diff libs | g1-m20 older | ours is ahead: leave |
| `🎨️styling/🔤️tokens` | three origins older | ours is ahead: leave |
| draw `🚪️io/🦀️.rs`, `📢️fault-notices` | all origins older | ours (written here): keep |
| `🕸️NodeGraph/🦀️.rs` vs g1-m07 | g1-m07 calls `set_marks`, `paint.marks`, `pointer.drop_rows` that exist nowhere | stays on our previous version |

## Signature and enum review (four readers, 2026-12-24)
Fixed: `🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🦀️.rs` defined `bounded_nesting` twice here (inline fn and `mod nesting`); all origins have only the module. Taken from g1-m07 with the module's missing test file. No other error was found in non-test code of the closure; OS crates clean.
Test targets, repaired (backups `🗃️backup-dec24/test-repairs/`): `text-draft` got `live`/`revision`; the contract `InputProps` literal got `max_length`/`max_bytes`; draw's `drawing_cad_title_copies_unicode_across_funded_turns` was removed: the export producer borrows the document now, so there is no title copy left to observe. Open: `lopdf` and `dxf` dev-dependencies are not in the root lock (cargo adds them on the first test build; `--locked` fails).
Outside the closure, will fail when those crates are built (their authors'; passed to a0e30c1): semio `flow`, `value`, `graph` import/export mount 15 files that are absent here and present on g1-m07, g1-server and g1-m18; `SlideShape::Placeholder` gained `blocks` but the deck exchange pptx code and four test literals do not; semio mesh export lacks the dxf dependency and document export lacks `semio-framework-value`.
Coverage: following mounts inside inline modules gives 126 differing files compiled by closure crates, 124 of them already in the reviewed list; the other two (png `✏️editor` and its companion test crate) were read afterwards: no mismatch.

## Order of native checks
Run from the repository root, in this order; stop at the first failure, fix, rerun the same line. The crates are deepest dependencies first. A command is meant to take at most about ten minutes; the first one of each manifest is cold and may take longer (one cold `check` of node-graph took over five minutes). Durations are not measured. The hub manifest comes last. Then the same lines with `--target wasm32-wasip2`.

1. `🧰️framework/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🧰️framework/Cargo.toml" -p semio-ui-styling -p semio-framework-kernel-history -p semio-framework-io-schema -p semio-ui-scene-plane -p semio-ui-scene-views -p semio-framework-kernel-media-jobs --lib
   ```
2. `🧰️framework/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🧰️framework/Cargo.toml" -p semio-ui-scene -p semio-ui-declaration -p semio-framework-kernel -p semio-framework-manifest-actions -p semio-framework-manifest-plugin -p semio-framework --lib
   ```
3. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" -p semio-s-artifact-draw-drawing-descriptor -p semio-s-artifact-draw-drawing-notices -p semio-s-artifact-draw-drawing-model -p semio-s-artifact-draw-drawing-io -p semio-s-artifact-draw-drawing-editor-session -p semio-s-artifact-draw-drawing-editor-commands --lib
   ```
4. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" -p semio-s-artifact-draw-drawing-read -p semio-s-artifact-draw-drawing-write -p semio-s-artifact-draw-drawing-editor-io-commands -p semio-s-artifact-draw-drawing-editor -p semio-s-artifact-draw-drawing --lib
   ```
5. `✏️s/🔌️plugins/🗄️stdio/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🗄️stdio/Cargo.toml" -p semio-s-artifact-stdio-contract-assembly -p semio-s-artifact-stdio-contract --lib
   ```
6. `Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "Cargo.toml" -p semio-framework-kernel-json -p semio-os-spr -p semio-os-store-text-io -p semio-os-io -p semio-plugin-abi -p semio-plugin-actor-host --lib
   ```
7. `Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "Cargo.toml" -p semio-plugin-ownership -p semio-plugin-decl-views -p semio-plugin-decl-media -p semio-plugin-window-transient -p semio-plugin-job -p semio-plugin-peer --lib
   ```
8. `Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "Cargo.toml" -p semio-plugin-decl-registry -p semio-plugin-extension -p semio-plugin-instance-typed-ops -p semio-plugin-reactor-wit-bridge -p semio-plugin --lib
   ```
9. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-dxf-snapshot -p semio-s-artifact-stdio-semio-base -p semio-s-artifact-stdio-dxf-diff -p semio-s-artifact-stdio-dxf-schema -p semio-s-artifact-stdio-bmp-snapshot --lib
   ```
10. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-semio-document-io -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-image-io -p semio-s-artifact-stdio-bmp-schema -p semio-s-artifact-stdio-jpg-inferences --lib
   ```
11. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-dxf-inferences -p semio-s-artifact-stdio-bmp-mutations -p semio-s-artifact-stdio-dxf-mutations -p semio-s-artifact-stdio-semio-presentation-snapshot -p semio-s-artifact-stdio-semio-presentation-examples --lib
   ```
12. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-dxf -p semio-s-artifact-stdio-json-io -p semio-s-artifact-stdio-json -p semio-s-artifact-stdio-semio-presentation-mutations -p semio-s-artifact-stdio-png --lib
   ```
13. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-svg -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-image-export -p semio-s-artifact-stdio-pdf --lib
   ```
14. `🌎️hub/Cargo.toml`
   ```
   repo cargo --store=shared --configuration=prototype -- check --manifest-path "🌎️hub/Cargo.toml" -p semio-s-artifact-stdio-semio-drawing-pdf-import --lib
   ```

## Repo limits crate (not part of the draw closure; run after the last step above)
`🚧️limits/🔒️lock/🦀️.rs` (required path dependencies report `member`/`dependency` like the TypeScript twin) and `⌨️command/🦀️.rs` (`--gate` goes to TypeScript) are not compiled:
```
repo cargo --store=shared --configuration=prototype -- check --manifest-path "./Cargo.toml" -p semio-framework-repo-limits-command --lib
```
