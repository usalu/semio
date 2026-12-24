# Central builds

Since 22:31 the coordinator runs all builds, one at a time, because parallel builds starved each other of memory. Agents write code and list their test commands in their report; only failures go back to them.

Order (nothing here has passed yet):

1. `check -p semio-os-io --lib` (dependency fix; the layout session waits for it)
2. cad law tests: `test -p semio-os-io --lib -- io_mechanism::laws` (the kernel target was wrong); then the runtime check: `repo --language=en cargo --store=shared --configuration=prototype -- check --keep-going --message-format=short -p semio-framework-io-schema -p semio-framework-manifest-plugin -p semio-os-kernel -p semio-plugin-host-routers -p semio-plugin-host -p semio-plugin-extension -p semio-os-mcp -p semio-os-run -p semio-os`
3. hubs-geometry: `test -p semio-s-artifact-stdio-semio-mesh-export --lib edge_tests` in the `🧿️semio` workspace
4. hubs-media: compile check of its seven crates, then its five filters (`report-hubs-media.md`)
5. hubs-text: `placeholder_text_survives_the_way_through_pptx` (`report-hubs-text.md`)
6. formats, raster, layout, cad: the commands in their reports
7. first end to end chain: cad -> drawing -> svg -> file
8. puzzle, block, lowpoly, remodel, bim, gis, architect: builds cancelled at 22:14 or 22:31, never ran

## To fix before or with the builds

- raster registers its image edges with a direct `io_register` in its composition's `plugin()`. Move them to `.io_entries(...)` on the artifact declaration, as layout does, so they register transactionally and `describe` lists them.
- raster and layout: committed component descriptors under `🌎️hub` need regenerating.
- formats: run the `repo test-rust` commands in `report-formats.md`, plus the existing stl, gltf and ifc 4x3 tests (decoder safety fixes). Decision needed later: DWG content is only ever written as AC1024, so draw and note should move from `ac1018` to `ac1024`.
- hubs-text: regenerate the stale presentation record spec and the row and byte counts of both SQLite semantic fixtures before its test; check the committed `.pack.semio` and `.dsl.semio` assets.
- Never run two of these at once: alone, the io check did 18 steps in 40 s; with two others, 1 step in 30 s.
- runtime: 40 committed descriptors with `ioEntries` still have the old row shape and will not decode. After its check is clean and the central Layout build is done, run `repo components describe --all --profile prototype` once, before starting any host.
- runtime, not as briefed: a route is still refused when one of its hops belongs to the plugin whose call is in flight. That blocks the most common case, a plugin exporting its own document. It must run after the call has yielded. Send back with the first failures.

## Results

- 23:12 `semio-os-io` compiles (two dependencies and one import added).
- 23:2x `io_mechanism::laws`: 14 of 14 pass with the encode limit set to the capacity of the snapshot grant (16 MiB), as real jobs set it. With the earlier 1 MiB, the composed import law failed.

## Known limits

- Packing any document charges about 0.4 MB to the run's cumulative allowance, however small it is, and nothing is released (measured: 397 KB for a parent alone, 797 KB with one child, 1196 KB with two). At 16 MiB a composed import holds about 40 children. The fixed cost sits in the pack encoder (its scratch memory). Fix there before claiming large composed imports work.

## Results of the integrator (23:00 on 23 to 02:35 on 24)

All through `repo cargo --store=shared --configuration=prototype -- ... --offline`.

- Step 2: `check -p semio-os-kernel -p semio-plugin-host-routers -p semio-plugin-extension -p semio-plugin` EXIT 0. `semio-framework-io-schema`, `semio-framework-manifest-plugin`, `semio-os-io` checked clean in the wider run; `semio-os-store-sync-folder` failed there (sync conflict, since merged by the coordinator), so plugin-host, os-mcp, os-run, os were not checked.
- Fix: added `PluginLifecycleFailure::contained_fault` (`🔌️plugin/🏛️ownership/⚠️failure`); `semio-plugin-instance-typed-ops` did not compile without it.
- `🧿️semio/Cargo.lock`: added missing blocks, then `update --workspace --offline` (also patch bumps of bumpalo, crc32fast, encoding_rs, libc, log and others). `semio-image-export` dev-dependency `lopdf` set to `default-features = false` (default pulls `jiff`, not in the registry).
- One run without `--offline` made repo cargo download the locked graph from crates.io at 23:23 (reported to the coordinator).
- Carrier tests svg: NOT RUN. `test -p semio-s-artifact-stdio-svg --lib -- carrier_laws` fails to compile the lib test target: 18 errors in `svg 1.1/base/io/sqlite/snapshot/tests` (stale calls of the retained snapshot API; not ticket code).
- obj, gltf, stl carrier tests and cad workspace: not resolvable offline (`tobj`, `gltf`, `stl_io` not in the registry).
- 02:43: `check -p semio-os-store-sync-folder -p semio-plugin-host -p semio-os-mcp -p semio-os-run -p semio-os` EXIT 101: E0407 `forwards_child` / `field_nests` in the value framework (half-published change from another machine). Sync-folder tests not run.
- 03:32 `check -p semio-os-store-sync-folder` EXIT 0.
- 04:0x `test -p semio-os-store-sync-folder --lib`: needed a `semio-framework-value` dev-dependency and a `u64`->`usize` cast in the durability tests. The test binary, run with `SEMIO_TEST_ARTIFACT_DIR` set (plain `cargo test` does not set it): 8 of 9 pass single-threaded. FAIL `an_acknowledged_edit_writes_bytes_that_do_not_depend_on_the_document`: bytes per edit for documents of [10, 10000] edits are [557, 559]. `heads_follow_appends...` failed in parallel only (two tests shared one temporary folder; folder name made per thread, not rebuilt).
- 04:42: host check (plugin-host, os-mcp, os-run) refused with EXIT 75, disk 7.7 GiB free of 8.0 needed. IFC catalog manifests no longer reference `🧩️components`. `🧿️semio` `metadata --offline` EXIT 101: `regex v1.13.2` is locked but not in the registry. Layout-io check not started: disk 7.3 GiB, below the 9 GB floor.
