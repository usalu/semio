# 🧩️ Integration steps of the coordinating session

Open steps, in order. Each needs the artifacts to compile first.

1. Land the crate splits (`compile-splits.sh`, then `repo land check` and `repo land`), with `Cargo.lock` refreshed.
2. Refresh the lock files for the new gismap dependencies: the standalone `Cargo.toml` and the viewer crate now use the stdio csv and xml artifacts.
3. Regenerate `🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json` with its generator, plus the schema catalog and the derive index. Reasons: commands `deleteSelection` and `setFeatureProperty`, the terrain utility `terrainMeasure`, viewer config mutations, DWG dialect ac1018 to ac1024, GPX, KML and CSV composer claims.
4. Run `repo run @semio-tech/s-dev-composition:generate` before any site build: `/osm` is now `staticDelivery: "direct"` and the tile routes have a `maxZoom` (see `tiles.md`). Without it the published Image and Combined modes would be blank.
5. Terrain, after its crates compile: rebuild the terrain WASM (new uv arrays), and in `♾️infinite/🌍️world` honour the style fields `displayMode` and `colorRamp` with `mesh.ramp_uvs(mode)` and `display::colour(mode, ramp, uv)` instead of `hypsometric_color` (WGPU parity). The React legend and load status are mounted.
6. Test map and terrain in the browser, React and WGPU.

Keep: the additive English and German label keys in `🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` and `🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`.

Before every verification run `python3 overwritten.py`: whole files are replaced when two machines edit them at the same time. On 2026-12-23 at 03:45 this removed 20 map labels, and at 03:51 the GIS entries of `.claude/launch.json`; both are merged back.

## 23 December, 13:30: crate splits superseded

- The four staged splits (pending-raster, shell-activation, shell-transitions, flow-host-vocabulary) no longer apply: other machines restructured the same code. The live tree measures 1057 GIS browser crates, 0 errors, one over the limit.
- That one is `semio-plugin-reactor-turn` (268694 of 262144 bytes). `shared/reactor-control-response.py` stages its control-response lane as `semio-plugin-reactor-control-response`; the turn crate then measures 245809 bytes.
- Files other machines published callers for but never published themselves: `vcs/🚪️io/💾️binary/🌊️edit-identity` (arrived from g1-m18's side at 12:22, our equality test is mounted on it) and `kernel::history_head_edit_id` (g1-m14; written here). Blockers g1-m07-642 and g1-m07-643.
- The shared camera framing fixture now expects the viewport zoom both renderers apply to a preserved parallel camera.

## 23 December, 20:45: state after the restart of the Mac

- The missing files have arrived: `gap-stage.py` reports 0 missing crates, `fill-ins` is empty, so `gis-cargo.sh` builds the live tree.
- Step 3, the descriptor (`🧩️component/🔣️.json` and `🛂️.descriptor.semio`, both from 20 December) is written by `components describe <plugin-id> --profile prototype` (`🎛️commands/🚀️release/🟦️.ts`, class `ComponentsScript`). It builds the component, so it can only run after the artifacts compile. The catalog has its own command: `repo ✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts generate`.
- Confirmed missing in the descriptor: `setFeatureProperty`, `deleteSelection`, `terrainMeasure`, `configureTerrainDisplay`, `fitTerrainView`, composers for GPX and KML. DWG ac1024 is already there.
- The GIS entries of `.claude/launch.json` had been overwritten again and are restored (gis2d, gis3d, React and WGPU).
- The five suites of `@semio-tech/gis-js:test`, run with `repo test-file`: 5 files, 9 tests passed. The target itself was not run (the graph needs more memory than was free).
- Compiling waits for memory: the three `semio` MCP gateways of the GIS sessions reserved 1 GB each and were stopped (blocker g1-m07-646).
- Each artifact is its own Cargo workspace (the root only excludes it). Compile with `gis-cargo.sh check -j 3 --workspace --manifest-path "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/<artifact>/Cargo.toml"`; `-p semio-s-artifact-gis-gismap` in the root fails with "did not match any packages".

## 23 December, 21:45: reviews by reading (nothing compiled)

- Map Rust: four fixes (mirrored latitude in `goTo` and `fitSelection`, dead trait, command count 29, missing text for `gis.map.place-unknown`). `focus_feature` had the same latitude bug and is fixed with a test that checks the drawn position.
- Tiled map surface, drop argument, hub inference: no provable error found. WGPU attribution and status texts have no accessibility nodes and the credits are no links (map session).
- Terrain: sub-metre brush steps cut off in WGPU, over-long strokes dropped silently, no live preview, untranslated missing-sample refusal, fill missing without a button, grade by drag affects one region (terrain session).
- Texts: number formats, ids shown to users, zoom level names and German wording are being fixed. The finding "German overlay errors never reach the user" was false: `fault_notices()` registers both languages.
- Fleet: `fleet-check.sh` starts each attempt right after a new replica cut (blocker g1-m07-649); so far no worker had 6 GB free.
- 21:50: `🌍️world/🧩️components/🫥️occlusion/🦀️.rs` and `World3dHost/🧫️fixtures/🫥️occlusion.json` (marquee selection of visible faces, another machine's work) had not arrived here. Placed unchanged from the fleet: g1-m02 and g1-m15 hold byte-identical copies. The incoming queue of this Mac shows 815 files since 20:29, so more may be missing.

## 23 December, 22:05: order for the app test (details in `app-test.md`)

1. Artifact checks and tests green, map and terrain Rust quiet (no session editing it).
2. `repo run @semio-tech/framework-surface-rs:wasm`: the surface WASM is absent, and a present one is never rebuilt when sources change.
3. `components describe gis stdio --profile prototype`: the committed descriptors are on app channel 25, the host on 27. This rewrites `🧩️component/🔣️.json` and `🛂️.descriptor.semio` of both, and closes step 3 of the first list. Check first that nobody else regenerates `stdio`.
4. Start one playground at a time. The React entries in `.claude/launch.json` now set `S_OS_PORT` (6040, 6083); without it the server takes a random port.

Never use `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` for this test: it would serve modules of 22 December without the new features.

## 23 December, 22:40: locks and missing files

- Before their turn, all queued builds would have failed: four crates of other machines had not arrived (`gif/encode-job`, `pixels/pages`, `view/empty-state`, `artifact-access`), and the terrain and hub locks were stale. The crates are placed from the fleet (`fetch-missing.py`: identical bytes on two machines, never overwrites), the locks are refreshed offline without external changes, and all four (root, hub, gismap, gisterrain) pass `--locked`.
- `gis-cargo.sh` now does both before each build.
- New `geo` 0.31 (hub GIS) and `geojson` 1.0 (gismap laws) are test references pinned with checksums.
- WGPU opens external links (http and https only); 60 TypeScript tests pass, Rust not compiled.

## 24 December, 01:30: store-sync is unfinished for everyone

- `semio-os-store-sync-folder` and `-native` do not compile on any machine: `🧹️compaction.rs`, `🫥️actor-payloads` and the actor persistence call code that the main files do not have. The repair is the stage `cas` of ticket 26/12/14/GET-XLSX-PLUGIN-WORKING-END-TO-END (on its author's machine, see `landing-plan-1223.md`). It is not ours to land. **The app needs it too:** a hub build fails without it.
- Until then `gis-cargo.sh` builds in an overlay with `fill-ins/`: the compaction of commit efdf149e, `write_archive` returning the bytes, and the re-export of `payload_reference`. Never copy them into the live tree.
- A comparison with g1-m15 and g1-m02 showed no outdated framework file in the first half of 49,000 candidates; the 20,000 queued files do not mean that this tree is old.
- The first full gismap build compiled 448 crates and the renderer check over 500 without an error in GIS files.
