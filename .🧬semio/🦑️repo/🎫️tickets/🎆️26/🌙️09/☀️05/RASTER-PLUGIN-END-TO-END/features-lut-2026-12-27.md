# 🧊️ Lookup tables as assets, 2026-12-27

## r2 (apply this one)

`features-lut-2026-12-27.r2.patch`, SHA-256 `8efa4ecc457ecf7b5c30e2f30bba828ec1de2943270080697bc2d0c3614296ef`, 54 files (one new). Same position and count delta (−1/−1). The sections below describe r1 except where r2 says otherwise.

- **Draft keeps its table:** the process holds drafted tables; preview and apply file a missing one again (apply adds it before the leaf and releases it after, when no layer shows it). An import releases only tables it replaced or this process drafted, never another writer's.
- **Bounded reads:** filter apply and preview read entries in place from the asset (`apply_stored_lookup`, at most 768 entries ahead); the one-shot composite fills tables in `advance` turns with a checkpoint between them.
- **Job tests:** `🎞️reserved-import/📂️file/🧪️tests` (success, cancel after every turn, close, malformed): `test -p semio-s-artifact-raster-raster-editor --lib cube`.
- **Sync limit:** its own notice (en, de).
- Ran for r2: the standalone Rust cube and effect checks (in place equals kernel for 1D and 3D), the `node` checks, parse checks, patch apply on the current candidate.

Patch `features-lut-2026-12-27.patch` (SHA-256 `9c753ece8b92d68f7afc29c8845ba1d674bed26d77a835b1e9703c290d43301b`, 51 files). It goes **last**, on the candidate that already holds style r2, eyedropper r2, the UI test patches, `stack-fixups-candidate2` and d2 r2; `patch -p1 -F0 --dry-run` passes there. Workspace: `~/raster-features-lut/{base,new,files.list}`. Python oracle: `features-lut-oracle.py`.

## Design

- The table is an asset `lut-<content hash>` in the document's `assets`, an RGBA8 image like a pixel layer's: `size × size²` (3D) or `size × 1` (1D), alpha 255. Entries stay 8-bit.
- The `cube` parameter is `{}` (identity) or `{asset, dimensions, domainMax, domainMin, size, title}`, domain in integer millionths, within ±64. The 4096-byte text path is removed.
- Parser (Rust and TypeScript twins): 1D to 16384, 3D to 65, `TITLE` (64 characters kept), `DOMAIN_MIN/MAX`, `LUT_1D/3D_INPUT_RANGE`, comments, 16 MiB file, 1024-byte lines; every refusal names line and fault, shown in English and German.
- Import: `importCubeFile` is its own retained job (`RasterCubeFileJobFactory`, next to the PNG file job). Turns: 64 KiB text, 16384 entries, 32 KiB hash. Progress stages, cancel through the job, nothing published before the last turn. One edit: `add-layer-asset`, `change-layer-adjustment-parameter` per layer, `remove-layer-asset` for tables nothing shows.
- Lifetime: undo restores a released table through the asset mutation's inverse; duplicated layers share the key; layer delete, flatten/merge, kind change and `cube` reset release it unless another layer or the draft shows it; the next import releases orphaned tables; JSON import repoints renamed keys.
- Compositor: the retained preparation copies the table within its byte grant (phases 20 and 21).
- UI: the row reads `Lookup table · Title · 3D 33×33×33`.

## Cost per pixel

- 3D (tetrahedral): 6 reads of prepared axis values, 3 comparisons, 4 corner reads, 12 multiplications, 9 additions, 3 divisions by 65280; then the amount mix (6 multiplications, 3 additions, 3 divisions).
- 1D (linear): 3 table reads (amount baked in).
- Standalone `rustc -O`: a 65³ file (7.4 MB) reads in about 20 ms; 4 million 3D samples in about 17 ms.

## Count delta

Retained tool ids −1 and retained publication contracts −1 (`importCubeFile` left that factory). Bounded first-step proofs ±0 (it has its own). Commands ±0. The numbers in the wire-law test are untouched (73/106/73 → 72/106/72).

## Shared files

- With brush (`features-brush-2026-12-27.patch`): `✏️editor/🎚️config/🧬️schema/🔣️.json`, `✏️editor/🖥️app`, `🗣️terminology`, wire-and-action-bridge laws, `🧬️schema/📢️fault-notices`, `🧬️schema/🧬️mutations/{🦀️.rs,🟦️.ts}`, pixels `🪄️materialize/🌿️value`.
- With style: already stacked under this patch (terminology, config schema, wire laws, app).

## Ran

- Rust cube module with all fixtures, and adjust `schema + effect + cube` as a library: standalone `rustc` with the `RetireOwned` derives stripped.
- TypeScript under `node`: cube fixtures, the lookup adjustment case, kernel parser, apply-filter parser. three.js loader values and titles against the 3D fixtures (within 1).
- `rustfmt` parse of every changed Rust file, JSON parse of every changed JSON.

## Not done or not verified (r2)

- **No cargo and no bun.** All raster-crate Rust is only parsed; expect type errors. The two `🟦️.ts` test files and the new or changed Rust tests have not run.
- A drafted table is kept by the process (8 tables). If it is removed from the document **while the app is closed** (another writer), the draft is refused after restart and the file is loaded again.
- A draft abandoned by switching the filter kind stays in the document until this process's next import.
- `Kernel::new` still copies a table (at most 824 KB) once per compositor adjustment layer.
- Filter apply and preview remain one step over the whole image, as for every filter; the table is no longer read as a whole there.
- Images are not stored in chunks, so tables are not either: above 40×40×40 (258,048 bytes) a table stays on this device and the notice says so.
- 1D tables above 16384 entries are refused; a file with both a 1D shaper and a 3D table is refused.

## Tests to run

```sh
C="repo cargo --store=shared --configuration=prototype --"
FW=🧰️framework/Cargo.toml
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
P=semio-s-artifact-raster-raster
$C check --manifest-path "$RA" -p $P-model -p $P-mutations -p $P-io -p $P-editor-commands-paint -p $P-editor-commands -p $P-editor -p $P-editor-assembly --tests
$C test --manifest-path $FW -p semio-framework-pixels-adjust --lib
$C test --manifest-path "$RA" -p $P-mutations --lib
$C test --manifest-path "$RA" -p $P-editor-commands-paint --lib import_cube
$C test --manifest-path "$RA" -p $P-mutations-pixels-tests --lib apply_filter
$C test --manifest-path "$RA" -p $P-editor-tests --lib commands_
$C test --manifest-path "$RA" -p $P-editor-wire-tests --lib
$C test --manifest-path "$RA" -p $P-io --lib composite
```

Then the materialize tests of pixels, and with bun: `🧊️cube/🧪️tests/🟦️.ts`, `🎛️adjustment-params/🧪️tests/🟦️.ts`, the apply-filter effects and kernel-job tests. Check the test counts: package names and filters were read from the tree, not executed.
