# Raster/Image Octet Migration Remainder (2026-12-08)

Paths relative to `✏️s/🔌️plugins/`. `IMG` = `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image`.

## Summary

Source, schemas, TS guards and the Rust tests that read fixtures were already octet-aware (see `raster-image-octet-role-2026-12-08.md`). I audited every remaining test and fixture. I tried converting the array fixtures to base64, then reverted, because it contradicts the framework's current behaviour. The record-spec regeneration is still blocked on the build.

## Key finding: canonical JSON still emits octet arrays

`ArtifactCanonicalOctets` (`🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs`) returns `Node::Array`. The leaf tests print values with `to_json_string` and compare to the committed quintets (for example `🪣️fill-region/🧪️tests/🦀️.rs` lines 70 to 128, with `emit_committed_fixtures`). Those fixtures therefore must stay arrays: `bytes::from_value` accepts both forms for parsing, but the writer emits only arrays. I converted the following to base64 and then reverted them exactly (zero diff against HEAD afterwards):

- The 21 raster mutation fixtures under `✳️any/🧪️tests/🧫️fixtures/🧬️mutations/**`.
- `IMG/🧪️tests/🧫️fixtures/**`, which includes the `🖼️mutate-semio-image` fixtures. The `🖼️mutate-semio-image` Rust and Python harnesses share the `🧬️mutations` fixtures with the leaf tests, so they need arrays too. I restored both harnesses from HEAD.
- `IMG/✏️editor/🧪️tests/🔬️unit/🔣️natural-file.json`.
- `✉️base/🧪️tests/🧫️fixtures/🖼️apply-image-applied/*.json`.
- `✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️complete-semantic.json`, including its `valueBytes`.

Net file changes from this session: none. All edits were reverted.

Open decision for you: making the canonical writer emit base64 would make the schemas, TS and Rust agree on the wire form, so that all array fixtures could become base64. I did not do this. It means a new `Node` variant in the budgeted and paged streaming encoder, which I could not compile or verify. Until then the wire form is "writer emits arrays, readers accept base64 or arrays".

## Test audit (static)

- Rust tests that build or inspect `samples`, `rgba8` or `icc` use `Vec<u8>`, `vec![..]` or `decode_base64` correctly:
  - the raster mutation unit and companion tests;
  - `write-pixel-region` tests;
  - `🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit`;
  - `select-pixels` companion;
  - host `pixel-work.rs`, which builds `WritePixelRegion` with `Vec<u8>`.
- Raster text grammar (`🚪️io/📝️text/🧬️mutations`) already carries samples as base64 octets (`RasterMutationOctets`).
- Image and raster `receiving.json` (binary format) carries explicit bytes beside base64, so no change is needed.
- `🔺️diff/🧪️tests/🔬️asset-capacity-vectors` uses empty frames, so no change is needed.
- Scan of all repo `*.json`, `*.semio` and `*.md` for `"rgba8"` or `"icc"` followed by `[0-9`: no matches after the revert, apart from the intentional `receiving.json`.

## Record spec and schemaHash

Stale: `IMG/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` still has `rgba8` and `icc` as `list<uint>`. The committed `schemaHash` is `45c033e2ab69d1ef…`. The law test is `🧿️semio/🧪️tests/🗺️record-spec/🦀️.rs`. It prints `RECORD-SPEC|<name>|<json>` lines under `SEMIO_RECORD_SPEC_WRITE=1` and does not write files itself. Its package is `semio-s-artifact-stdio-semio` and the test target is `record_spec_law`.

Command:

`SEMIO_LANGUAGE=en SEMIO_RECORD_SPEC_WRITE=1 repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-stdio-semio --test record_spec_law -- --nocapture`

After the run, write the image line to the committed file with `json.dumps(obj, indent=1, ensure_ascii=False) + "\n"`. I checked that this byte-reproduces all 17 committed record specs. Keep the `annotations` key if one exists. The image spec has none. Then check whether `IMG/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio` and the pack fixtures change. The Python record-document codec in `🧿️semio/🚪️io/💾️binary/🎒️record-document/🐍️.py` must learn the new shape for octets.

## Test results

- The generated-source step now works. The earlier "Repository Cargo cannot start natively" failure did not recur.
- First try: a wrong package name, `error: package ID specification … did not match any packages`.
- Second try, with the right name: the workspace compiled many crates, then failed with `No space left on device (os error 28)` in `.cache/b/r/m/u/l/peeffa/...`. That is the known full Rust image (30 GiB) from problem 9 in the progress report, not a code error. The host has 43 GiB free, so the cache image needs `repo cache gc --reclaim`. Log: `/private/tmp/claude-501/s/428942621170/scratchpad/recspec2.log`.
- Not verified, so retry after a cache reclaim:
  - the record-spec output;
  - `valueBytes` of the image `semantic.json` against the Rust consumer: `full` 833 and `metadataRetainingEmpty` 129, plus `publicIo` 877/875 and 173/171, which are unchecked;
  - the image and raster leaf tests.

## Not touched

The `[stallprobe]` debug prints are untouched.

## Update 2 (coordinator follow-up)

### Step 1: image record spec (done statically, Rust verification pending)

- Wrote `IMG/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` with `rgba8` and `icc` as `{"kind":"bytes64"}` (`bytes64` is shape tag 6 in the Rust `schema_hash` writer and in the Python codec). The new `schemaHash` is `87e1a43eaa854a2733a64f57a1d905bae29547dd2eba979e3e56281eab12271d`.
- I computed the hash with the independent Python record-document codec (`🧿️semio/🚪️io/💾️binary/🎒️record-document/🐍️.py`). First I confirmed that this codec recomputes the old hash `45c033e2…` exactly and that it re-encodes both committed packs byte for byte, so the method is sound.
- Regenerated both `🎒️.pack.semio` fixtures that carry an image, by decoding with the old spec and re-encoding with the new one:
  - `IMG/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio`
  - `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📚️examples/🖼️swatch/🖼️assets/🎒️.pack.semio`
- Script (kept): `image-record-spec-octets.py` in this ticket folder. It has a `check` mode and a `write` mode.
- No other file in the repo holds the old hash.
- Not yet verified by Rust: `record_spec_law` has to confirm that the derive produces the same graph. The run was compiled but killed with exit 143 before the test executed. The Rust record pack also has to match the Python bytes for the two packs.

### Step 2: image sqlite tests

Not run. The Rust image sqlite tests live in package `semio-s-artifact-stdio-semio-sqlite-laws-5` (lib, path `🧿️semio/🧪️tests/🪶️sqlite/🧮️subset-laws-5`). This lane was paused and killed by the coordinator for cache space. The sqlite test file for image is `IMG/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`. `semantic.json` `valueBytes` (833 and 129) and `publicIo` (877/875 and 173/171) are unverified in Rust. The TS test already passes 5/5 with the 833 and 129 values.

### Step 3: canonical writer emits base64 (not started in code)

Blocked on build capacity, and the blast radius is larger than the fixture list. Findings from static analysis:

- There are three JSON writers for octets, and all three must change together:
  1. `🧰️framework/🔨️modules/🎒️pack/🔤️json/🌉️dsl-value-bridge/🦀️.rs` line 15: `DslValue::Bytes` becomes `Value::Array`. This is the path of `to_json_string`, which the leaf tests use.
  2. The `ControlledWriter` in `🎛️controlled-and-borrowed-bridge/🦀️.rs`, which has measure and write passes. Both passes must agree.
  3. The streaming canonical tree: `ArtifactCanonicalOctets` and `ArtifactCanonicalPagedOctets` return `Node::Array`, and the `DslValue` tree returns `Node::Array` for `Bytes`. A base64 form needs a new `ArtifactCanonicalJsonText` variant, for example `Octets(&dyn ByteReadSource)`, whose `next_byte` yields base64 characters by index. Base64 never needs escaping, so the escape logic is unaffected. The variant breaks every exhaustive match on `Text::Contiguous | Native`. I found these in `🏪️store/.../pack-value.rs` (line 52), `🔋️energy/.../🧮️native-extent`, `📕️norm`, the PDF borrowed encoder and about ten test helpers.
- The octet role (`#[value(with = "…bytes")]`, `#[dsl(base64)]`, `DslValue::Bytes`) is used in about 60 framework crates (plugin media transfer, directory, store, DAG sqlite, neural, mesh and others). Their fixtures and tests that assert byte arrays would all flip at once, so step 3 needs a framework-wide fixture census before any edit.
- Test-first order I propose, once builds are allowed again:
  1. A new `pack-json` unit test that asserts `{"a":"AQID"}` for `[1,2,3]` from all three writers, including paged octets and the controlled writer's measure equals write.
  2. The three writer changes.
  3. A conversion script for the array fixtures (raster mutation fixtures, `🖼️image/🧪️tests/🧫️fixtures/**`, editor `natural-file.json`, base `apply-image-applied`, `complete-semantic.json`). I wrote this script and verified it: it round-trips the formatting byte for byte, and I used it earlier this session before reverting.
  4. The Python oracles: make `bytes64` in `🎒️record-document/🐍️.py` accept and print base64 (lines 1195 and 1248 to 1262), and the mutate-semio-image Python and Rust harnesses (`bytes_field`, `bytes_json`, plus Python `octets_of` and `wire_of`). I wrote these edits earlier this session and reverted them.

### Build status

- Four more compile attempts of `record_spec_law` ran with `CARGO_INCREMENTAL=0`. All were stopped before the test executed: by out-of-disk in the Rust cache image, or by the coordinator's SIGSTOP and kill. Logs are in the scratchpad `recspec3.log`, `recspec4.log` and `recspec5.log`.
- No Rust code was edited in this update.

### Files changed in this update

- `IMG/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json`
- `IMG/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio`
- `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📚️examples/🖼️swatch/🖼️assets/🎒️.pack.semio`
- Ticket folder: `image-record-spec-octets.py`, and this report.

### Static preparation for step 3 (nothing applied)

I did not edit `pack-json` or any other framework crate. Editing it while the raster verification runs would mark that run's builds stale and restart them.

- `octet-fixture-convert.py` (this folder): `forward` turns the array octet fixtures into base64, `reverse` restores the arrays. It covers the raster mutation fixtures, `IMG/🧪️tests/**` (including the mutate-semio-image fixtures), the editor `natural-file.json`, the base `apply-image-applied` fixtures and base `complete-semantic.json`. It preserves compact or pretty formatting; I had verified that round trip. After a forward run the sqlite `valueBytes` for `complete-semantic.json` must be checked against the Rust test, since I have no measured value for base.
- Order of work once cargo is free: add the failing `pack-json` writer test, then the three writer changes described above, then run the `forward` script, then update the Python and Rust harnesses, then run the leaf test packages one by one with `CARGO_INCREMENTAL=0`.

## Update 3: verification run result (steps 1 and 2 blocked by a peer API change)

- Run with `CARGO_INCREMENTAL=0` and `SEMIO_HOST_CAPACITY_DIRECTORY`: `record_spec_law` in package `semio-s-artifact-stdio-semio`. The whole dependency graph compiled this time. Log: `/private/tmp/claude-501/s/428942621170/scratchpad/rs6.log`, exit 101.
- It failed in the dev-dependency `semio-s-artifact-stdio-semio-sqlite-laws-5` (lib), which `record_spec_law` needs to build. There are two errors, both in the graph subset test `🕸️graph/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:102`:
  - `E0061`: `encode_sqlite_snapshot_native` now takes 4 arguments (a new `output:&mut Option<SnapshotReceivingOutput<IoPayload>>`), but the test passes 3.
  - `E0599`: the result is now `RetainedWorkOutcome`, which has no `unwrap`.
- Cause: a peer migration of the sqlite snapshot receiving API. The new trait method lives in `🏪️store/📜️space-history/📥️lifted/🚪️io/🦀️.rs` line 28. The image sqlite test (`IMG/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`) uses the same 3-argument call, so it will fail the same way once the graph test compiles. This is the peer's migration, not part of the octet work, so I did not touch it.
- Consequence: step 1 verification (`record_spec_law`) and step 2 (sqlite `valueBytes` and `publicIo`) cannot run until the sqlite tests across all subsets are migrated to the new signature. Both run unchanged as soon as laws-5 compiles.
- Step 3 stays unapplied. The patch plan is in `canonical-octets-base64-plan-2026-12-08.md` in this folder. I made no edits to `pack-json` or any other framework crate, per your correction.

### Complete list of files changed by this task

- `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` (new `bytes64` shapes and `schemaHash`)
- `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio`
- `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📚️examples/🖼️swatch/🖼️assets/🎒️.pack.semio`
- Ticket folder: `raster-octet-migration-remainder-2026-12-08.md`, `image-record-spec-octets.py`, `octet-fixture-convert.py`, `canonical-octets-base64-plan-2026-12-08.md`

## Update 4: step 3 landed (base64 writer, bulk receiver), verification status

### Changed (framework, under `🧰️framework/🔨️modules`)
- `🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs`: octet nodes emit base64 text in 256-byte flat windows and 4096-byte pages; `next_demand` and `next_demand_within`; no new cursor fields.
- `🎒️pack/🔤️json/🛫️encode/🔤️text/🦀️.rs`, `🛫️encode/🦀️.rs`, `🧱️core/🦀️.rs`: `ArtifactCanonicalOctetSource` and the `Octets` text variant.
- `🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs`: copy ceiling, bulk string and ASCII runs.
- `🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs`: exact receipt reserve, sized canonical scratch.
- `🌱️value/🌳️intrinsic/🦀️.rs`: `DslValue::Bytes` as base64 string.
- `🗣️dsl/🧬️schema/✨️derive/*`: `OptionBytes64` field kind and codegen.
- Tests: tree 1 MiB, text cursor vs `base64` crate, seal paged digest 1 MiB, receiving 1 MiB (at most 400 turns); fixtures flipped, `⚠️frontier.json` cumulativeCopiedItems 14, borrowed-source law oracle `"AH//"`.
- Packs: swatch `.pack.semio` regenerated (315 bytes) and verified equal to the Python record-document codec output; mutate pack already equal.
- Bytes differ from offset 149 because schemaHash changed (45c033e2 to 87e1a43e) and the shape changed from u8 list to bytes64; the old Rust derive had encoded `icc` as a list.

### Struct sizes (HEAD vs working tree)
- Tree cursor: no field added. `ArtifactCanonicalJsonText` 24 to 24 bytes, text cursor model 56 to 56. The store cursor growth (4832, 17424, 7648) does not come from this change.

### Test results
- pack-json and companion tree and laws: pass (retirement: 2 failures that also fail at HEAD, unfixed).
- Image suite: 14 ok, image-editor and image-diff excluded (peer compile errors).
- Raster suite: not complete. Blocked in admission: unit `raster_editor_commands` needs about 3647 MB, grant 2048 MB, host has too little free memory.
- jpg, pdf, wfc, lowpoly: not run (queued behind raster; earlier attempts failed with wrong package IDs).
- `record_spec_law`, `sqlite-laws-5`: still blocked by the peer sqlite API change.
- Brush-stall test: not run, by order.

### Update 4 addendum: final suite outcome (run ended)
- raster: NOT RUN (memory admission refused `raster-editor-commands`, needs about 3647 MB; "not a compile error").
- wfc, lowpoly, jpg: NOT RUN. The `repo` cargo wrapper itself failed to rebuild (`error[E0433]: cannot find module or crate machine_state` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli`), a peer change in the repo CLI, unrelated to octets.
- pdf: see `🗑️generated/suite-pdf.txt` (same wrapper failure expected).
- Rerun once the repo CLI builds and the host has free memory: `run-suite.sh` per suite.
