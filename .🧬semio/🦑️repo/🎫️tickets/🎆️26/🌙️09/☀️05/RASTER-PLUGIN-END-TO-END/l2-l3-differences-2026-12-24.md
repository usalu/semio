# 🔀️ l2 → l3: today's fixes and every remaining difference (2026-12-24, read only on l2, nothing built)

## Ported into l3

| what | state |
|---|---|
| `encode_pdf` path, `losses` and `append` mounted, `FaultCode::new(*code)` | already there when checked |
| raster `Cargo.lock`: the three mutation crates `append` needs for `io-formats` | ported (hand edit, as in l2) |
| export work: `document()` on a `Drop` type, borrow in `take_page` | ported |
| JSON import notices | `raster.import.json` and `…json-too-many-layers` already there. `…image-too-large` left out: see below |
| `paged-parent.rs` shortened docstrings (size limit) | ported |
| `worker-turn-budget.patch` (12:55) | applied; l2 itself does **not** have it |
| two rejected hunks of it | by hand: the `include!` of `🧮️import-turns` in `🥣️mounted/🧪️.rs`; the re-export of `arm_host_worker_turns`, `host_worker_turns_armed`, `HostWorkerTurnsGuard` |
| l3 adaptation of the settle law | the law now advances one turn at a time and answers blob writes (`context::answer_blobs`): with tiles the PNG import waits for the host to store blobs |

The "two extra hunks" colour named are **not written down** in `photo-import-turns-2026-12-24.md` or in colour's notes folder (newest file 09:56). The two rejects above are what l3 needs by reading; if colour meant others, ask colour. The blob answering is my own addition. Nothing is compiled or run (`rustfmt` parses the edited files).

## Method

- Today's l2 changes: the 22 files newer than 08:45, each compared with l3.
- Missing fixes anywhere: three-way comparison with `/private/tmp/l1` as the common base over the 2,019 files where l2 differs from l1. Before porting: 1,912 identical in l3, 57 merged in, 50 others read hunk by hunk. Every `.rs` file l2 changed that its hub closure compiles is also compiled by l3's.
- Crates: manifest closure of `semio-hub-raster-component` (l2 958, l3 987). Files per crate: lib root plus `#[path]`, `mod`, `include!`.
- "tile switch" = the file differs l1→`r6`; "colour wave 1" = `r6`→`r6-for-l3`; "l3 merge" = `r6-for-l3`→l3. Patch names are the ticket patches that touch the file. The labels are by file origin, not a line-by-line review of l3's own work.
- **(path)** = on the dependency path from `…-raster-io-formats` to the hub component. That path is `io-formats`, `raster-editor`, `editor-export-work` (l3 only), `semio-s-artifact-raster-raster`, `hub-raster-editor-app`, `semio-hub-raster`, `semio-hub-raster-component`; crates of it that are not listed below are identical.
- Surface paint, the renderers and TypeScript are not in the guest closure; only the three-way comparison covers them.

## Not explained by tiles or features (open)

1. **`raster.import.image-too-large`**: l2's JSON import calls `admit_document` (60 MiB of inline images) and raises it; l3's stores the images as tiles first and does not call it. Read as tile switch, so neither check nor notice was ported. Content owner should confirm that a tiled JSON import needs no size refusal.
2. **Photo probe**: resolved. l3's `🥣️photo` crate and `🪫️photo-import-probe` are removed (workspace member, profile, `Cargo.lock` entry, build-owners entry, script package list), as in l2.
3. **`📋️build-owners.json`**: the `editor-stroke` entries stay. l3 has these crates with real manifests, and the tile crates depend on them (l3 also has `editor-stroke-works`).
4. **`worker-turn-undo-law.patch`** (13:14, newer than the task): not applied. As written it repeats a `use` line inside one function (will not compile), and in l3 it needs the same blob answering.

## Found in l2 (for its owner; l2 is read only for me)

- `🪫️load-grant-sweep` calls `artifact_app_laws::bare_identity()`, but l2's `🧪️artifact-app-laws/🦀️.rs` no longer re-exports it (live dropped it). The l2 test build should fail there. l3 is fine.
- `🌎️hub/Cargo.lock.orig` is a stray file in l2.

## l3 ahead on purpose where l2's change looks missing

- Held previews: l2 has `expire`/`evict`; l3 keeps every held stroke (`held-strokes-kept-on-l1-split.patch`).
- `pointer_shift` moved to `🖥️raster-host/🕹️transform-tool`; `load-grant-sweep` asserts `completed == total` inside the loader instead of returning it; law counts 110 (l2 105); export tool list has `exportPsd`/`exportOra`.
- `turnRefusal` in `route-and-chrome` additionally knows storage-full; `exportSvg` wording changed with the bounded layer writer.

## Remaining differences per crate (100 crates in both closures, 508 files)

### raster (32 crates)

| crate | files | reason |
|---|---|---|
| `…raster-content-render` | 1 | l3 merge (1); patches: second wave, feature svg-json-export |
| `…raster-descriptor` | 40 | tile switch (38), l3 merge (7); patches: second wave, feature layer-styles, bounded compositor |
| `…raster-descriptor-diff` | 12 | tile switch (12); patches: second wave |
| `…raster-diff` | 7 | tile switch (7); patches: second wave |
| `…raster-editor` **(path)** | 19 | tile switch (12), colour wave 1 (2), l3 merge (12), same bytes, other crate after a split (2); patches: second wave, feature svg-json-export, feature export-profile, feature conflicts. tiles, colour, geometry and layer features, PSD/ORA, content fill |
| `…raster-editor-assembly` | 3 | tile switch (3), colour wave 1 (3), l3 merge (3); patches: colour wave, second wave, feature layer-styles |
| `…raster-editor-clipboard` | 9 | tile switch (6), l3 merge (4); patches: feature export-profile |
| `…raster-editor-commands` | 20 | tile switch (19), l3 merge (2); patches: second wave, feature svg-json-export |
| `…raster-editor-commands-2` | 7 | tile switch (4), l3 merge (4); patches: second wave, feature svg-json-export |
| `…raster-editor-commands-3` | 1 | l3 merge (1); patches: second wave, feature layer-styles |
| `…raster-editor-commands-paint` | 8 | tile switch (8), colour wave 1 (1), l3 merge (1); patches: second wave, colour wave |
| `…raster-editor-content-work` | 4 | tile switch (4); patches: second wave |
| `…raster-editor-draft-preview` | 2 | tile switch (2) |
| `…raster-editor-geometry` | 4 | tile switch (4) |
| `…raster-editor-geometry-work` | 2 | tile switch (2) |
| `…raster-editor-merge` | 1 | tile switch (1); patches: second wave |
| `…raster-editor-modes` | 9 | tile switch (7), colour wave 1 (1), l3 merge (4); patches: second wave, feature pen-registration, feature view-rotation-keys, colour wave |
| `…raster-editor-panels` | 17 | tile switch (8), colour wave 1 (2), l3 merge (13); patches: second wave, feature layer-styles, feature svg-json-export, colour wave |
| `…raster-editor-session` | 18 | tile switch (17), colour wave 1 (11), l3 merge (16); patches: second wave, colour wave, bounded compositor, feature accessibility-raster |
| `…raster-editor-stroke-work` | 4 | tile switch (4); patches: second wave |
| `…raster-editor-view` | 1 | tile switch (1); patches: second wave |
| `…raster-fault-notices` | 1 | tile switch (1), colour wave 1 (1), l3 merge (1); patches: second wave, bounded compositor, colour wave, feature export-profile |
| `…raster-host` | 12 | tile switch (10), l3 merge (1), same bytes, other crate after a split (2); patches: second wave |
| `…raster-host-pixel-pipeline` | 24 | tile switch (24), l3 merge (2); patches: second wave, bounded compositor |
| `…raster-import-ingress` | 7 | tile switch (6), l3 merge (3); patches: second wave, feature export-profile, feature accessibility-raster, worker turn budget |
| `…raster-io` | 13 | tile switch (9), l3 merge (8); patches: second wave, feature svg-json-export, bounded compositor |
| `…raster-io-formats` **(path)** | 20 | tile switch (15), l3 merge (9); patches: feature export-profile. PSD/ORA and tile API (`InlineAssets`); lopdf dev-dependency and its PDF law out (`l3-lopdf-restore-on-landing.patch`, cache) |
| `…raster-io-media-bridge` | 7 | tile switch (6), l3 merge (3); patches: second wave, bounded compositor |
| `…raster-model` | 17 | tile switch (16), l3 merge (6); patches: second wave, feature layer-styles, bounded compositor |
| `…raster-mutations` | 14 | tile switch (14); patches: second wave |
| `…raster-mutations-pixels` | 21 | tile switch (20), l3 merge (1); patches: second wave, feature layer-styles |
| `…raster-opaque-coverage` | 1 | tile switch (1), l3 merge (1); patches: bounded compositor |

### pixels (10 crates) — bounded/tiled pixel kernels and new codecs

| crate | files | reason |
|---|---|---|
| `fw-pixels` | 11 | tile switch (1), l3 merge (10); patches: bounded compositor, second wave, feature export-profile |
| `fw-pixels-adjust` | 2 | tile switch (2) |
| `fw-pixels-colour` | 10 | l3 merge (10); patches: feature export-profile |
| `fw-pixels-export` | 8 | l3 merge (8); patches: feature export-profile, second wave, feature svg-json-export |
| `fw-pixels-layer-style` | 4 | l3 merge (4); patches: feature layer-styles |
| `fw-pixels-layer-style-render` | 4 | l3 merge (4); patches: feature layer-styles |
| `fw-pixels-png` | 6 | l3 merge (6); patches: feature export-profile |
| `fw-pixels-raster` | 1 | l3 merge (1); patches: bounded compositor |
| `fw-pixels-tiff` | 1 | l3 merge (1); patches: feature export-profile |
| `fw-pixels-tiles` | 8 | tile switch (5), l3 merge (5); patches: bounded compositor |

### plugin framework (34 crates) — render-work/media-export splits, history hooks, blob port, memory grant

| crate | files | reason |
|---|---|---|
| `semio-plugin` | 4 | tile switch (2), l3 merge (3) |
| `semio-plugin-actor-host` | 12 | tile switch (9), same bytes, other crate after a split (3) |
| `semio-plugin-app-builder` | 4 | l3 merge (4); patches: binding labels |
| `semio-plugin-child` | 1 | tile switch (1) |
| `semio-plugin-composition-publication` | 2 | tile switch (2) |
| `semio-plugin-decl-app` | 1 | tile switch (1), colour wave 1 (1), l3 merge (1); patches: feature conflicts, colour wave, second wave |
| `semio-plugin-decl-surface` | 2 | tile switch (2), colour wave 1 (2), l3 merge (2); patches: feature conflicts, colour wave, second wave |
| `semio-plugin-document-media` | 8 | l3 merge (5), same bytes, other crate after a split (3) |
| `semio-plugin-host` | 2 | l3 merge (2) |
| `semio-plugin-instance-app` | 2 | tile switch (2), colour wave 1 (1), l3 merge (2); patches: colour wave, second wave |
| `semio-plugin-instance-children` | 1 | tile switch (1), l3 merge (1) |
| `semio-plugin-instance-commands` | 2 | tile switch (2), colour wave 1 (1), l3 merge (2); patches: colour wave, second wave |
| `semio-plugin-instance-dispatch` | 2 | tile switch (2), colour wave 1 (2), l3 merge (2); patches: colour wave, dropped-stroke fix |
| `semio-plugin-instance-docs` | 6 | l3 merge (6) |
| `semio-plugin-instance-docs-envelope` | 1 | l3 merge (1) |
| `semio-plugin-instance-history` | 2 | tile switch (2), colour wave 1 (1), l3 merge (1); patches: colour wave |
| `semio-plugin-instance-jobs` | 11 | tile switch (6), l3 merge (2), same bytes, other crate after a split (4) |
| `semio-plugin-instance-ladders` | 1 | l3 merge (1) |
| `semio-plugin-instance-members` | 2 | tile switch (2) |
| `semio-plugin-instance-render` | 3 | tile switch (1), l3 merge (3); patches: feature conflicts |
| `semio-plugin-instance-stores` | 2 | tile switch (2), colour wave 1 (2), l3 merge (2); patches: colour wave, second wave |
| `semio-plugin-instance-typed-ops` | 4 | tile switch (4), l3 merge (2); patches: second wave |
| `semio-plugin-operation` | 3 | tile switch (3) |
| `semio-plugin-reactor-app` | 1 | tile switch (1), l3 merge (1) |
| `semio-plugin-reactor-lifecycle` | 1 | tile switch (1) |
| `semio-plugin-reactor-turn` | 3 | tile switch (2), l3 merge (2); patches: reactor split |
| `semio-plugin-retained-command-operation` | 2 | tile switch (2) |
| `semio-plugin-runtime-instances` | 1 | tile switch (1), l3 merge (1); patches: worker turn budget |
| `semio-plugin-runtime-ops` | 2 | l3 merge (2) |
| `semio-plugin-runtime-ops-document` | 1 | tile switch (1) |
| `semio-plugin-testing-laws` | 2 | tile switch (2), colour wave 1 (1), l3 merge (2); patches: worker turn budget, mounted test split |
| `semio-plugin-time-travel-panel` | 3 | tile switch (3) |
| `semio-plugin-time-travel-turns` | 1 | tile switch (1) |
| `semio-plugin-tool-run-turns` | 1 | tile switch (1) |

### store and kernel (16 crates) — tile blob references and replay, document references

| crate | files | reason |
|---|---|---|
| `fw-kernel-history` | 8 | tile switch (2), l3 merge (7); patches: feature conflicts |
| `semio-os-kernel` | 2 | tile switch (2), l3 merge (2) |
| `semio-os-store-backbone` | 2 | tile switch (2) |
| `semio-os-store-engine` | 7 | tile switch (6), l3 merge (4); patches: feature conflicts |
| `semio-os-store-engine-bundle` | 2 | tile switch (1), l3 merge (2); patches: feature conflicts |
| `semio-os-store-engine-core` | 7 | tile switch (7), l3 merge (1); patches: feature conflicts |
| `semio-os-store-engine-live` | 2 | tile switch (2), l3 merge (2); patches: feature conflicts |
| `semio-os-store-one-item` | 1 | tile switch (1) |
| `semio-os-store-one-item-batch` | 1 | tile switch (1) |
| `semio-os-store-operation-wire` | 1 | tile switch (1) |
| `semio-os-store-space-member` | 3 | tile switch (3), l3 merge (2) |
| `semio-os-store-sync` | 10 | tile switch (10) |
| `semio-os-store-sync-native` | 6 | tile switch (6), l3 merge (1) |
| `semio-os-store-sync-wasm` | 4 | tile switch (4) |
| `semio-os-store-text-io` | 1 | tile switch (1) |
| `semio-os-vcs` | 1 | tile switch (1) |

### other framework (8 crates)

| crate | files | reason |
|---|---|---|
| `semio-framework` | 1 | l3 merge (1); patches: feature conflicts |
| `fw-manifest-address` | 2 | l3 merge (2); patches: binding labels |
| `fw-manifest-app-surface` | 3 | l3 merge (3); patches: binding labels |
| `fw-replication-mutation` | 3 | tile switch (3) |
| `semio-hub-raster` **(path)** | 1 | l3 merge (1). memory ceiling: the component asks for 2 GiB of guest memory |
| `semio-ui-scene` | 1 | tile switch (1) |
| `semio-ui-scene-plane` | 3 | tile switch (3), colour wave 1 (2), l3 merge (2); patches: second wave, colour wave |
| `semio-ui-styling` | 1 | l3 merge (1). regenerated from the same source (l2 generated file is older: no `MarkPalette`, other dark border values) |

### Only in l3 (29 crates)

`fw-pixels-content-fill`, `fw-pixels-materialize`, `fw-pixels-ora`, `fw-pixels-pattern`, `fw-pixels-psd`, `fw-pixels-psd-encode`, `fw-pixels-quick-mask`, `fw-pixels-symmetry`, `fw-pixels-tile-cover`, `semio-plugin-instance-render-work`, `semio-plugin-media-export`, `…raster-asset-metadata`, `…raster-content-hash`, `…raster-editor-authoring`, `…raster-editor-commands-image-tiles`, `…raster-editor-concurrency`, `…raster-editor-content-fill`, `…raster-editor-export-work`, `…raster-editor-image-store`, `…raster-editor-image-tiles`, `…raster-editor-layered-import`, `…raster-editor-pixel-commands`, `…raster-editor-pixel-works`, `…raster-editor-store-preparation`, `…raster-editor-stroke-works`, `…raster-io-layered-export`, `…raster-io-layered-import`, `…raster-io-tile-import`, `…raster-tile-delivery`. All are tile-switch, feature or size-limit split crates; l2 has none of their code.
