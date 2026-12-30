# 🥾 Start-up to the first pool row, 27 December (`boot`)

Measured on `http://127.0.0.1:6391/` (build of 26 December 17:01), Chromium headless, one visit each, Mac under load (load average 10 to 16). First pool row: 8.2, 8.2, 8.2 and 8.9 s. Probe: `turn-log-boot-dec27.ts` (turn log with what each request carried, the guest time of its reply, the DOM over time; `TRACE=1` adds V8 CPU samples). Outputs in `🗑️generated/boot/`. The release core has no names; functions were identified by the strings their code points at, so the names below are inferences, each backed by the source.

## The turns

| Turn (run 2; run 1 in brackets) | Guest ms | What it does | Cause |
|---|---|---|---|
| `activate` (request r1) | (1080 wall, download and compile) | loads the core | not guest work |
| `activate` event | 84 (77) | app activation | |
| `instance-open` | 805 (709) | parses and validates 10 definitions, builds the demo | CPU samples: about 420 ms resolving all 280 presets to pick 30 (`demo_stock` went through `shipped_catalogue`), about 220 ms JSON parse, about 150 ms `validate` of the embedded definitions |
| `surface-visible sourcing-pool` | 3296 (1889) | first pool render | 2.2 s of 2.3 s of wasm time in typology resolution: one synchronous `Evaluation::new` per row for dimensions and mass, one more per picture (up to 32). The rest of the wall time is lazy compile |
| `surface-visible` curated, preview | 12, 30 | first patches leave (pool 40 KB at about 6.3 s) | |
| other panels and sections | 1 to 30 each | | |
| example load: `load-operation-document` and about 140 drive turns | about 1000 in turns of 2 to 10 ms, one host round trip each | the shell opens the example "Demo" again ("Opening example Demo…" is on screen 5.3 to 7.3 s), then renders every surface a second time | the build boots the example on a static site. The current source already does not (`bootsExampleV1(…, staticSiteV1())`, `🐚️Shell/🔒️boot-and-locks/🟦️.ts`) |
| main thread | 260 long task, table mounts at 8.1 to 8.9 s | | a 1.1 s long task follows the first row (React render of about 1 900 elements), not examined |

Not causes: descriptor and JSON schemas (no visible time in the guest turns), search index (the empty query returns at once), stock building from the document, history bootstrap (small turns).

## Changes (Rust not compiled; `rustfmt` parses the changed files)

1. A table resolves nothing: `geometry_cache::request` queues an object without `Evaluation::new`; `measured` (mass, dimensions) and the row pictures use it, the geometry job resolves in its own steps (`🧬️schema/🧾️domain/🗃️geometry-cache/🦀️.rs`, `🖼️picture/🧾️rows/🦀️.rs`). Cells show `…` and empty pictures as they already did while pending. `geometry` (preview, grid) is unchanged.
2. The demo is built from its picked presets only, once (`📚️catalog/🧾️typology.rs`).
3. A module catalogue resolves its stock only when `kinds()` is asked for, so labels and typology trees cost no preset.
4. A start parses the embedded definitions without validating them; a test validates every one.

Tests added: the neutral law `🗃️geometry-cache/🧪️tests/🔬️unit/🔣️.json` with two tests beside it (job totals equal the engine's `evaluate`), and one law in `🧩️contributed/🧪️tests/🔬️unit/🦀️.rs` (embedded definitions sound, demo equals the module stocks). `🔁️transfer/🧪️tests` follow `kinds()`. No third-party cross-check was added; the existing solid oracles are untouched.

## In S26 (supersedes the list above)

All changes are now in `/Users/ueli/t/s26`; `APP` there differs from the shared tree (catalogue in `📚️catalog/🦀️.rs`, geometry cache in the domain crate). The four changes above were reapplied, plus:

5. A start reads no shipped definition. `📚️catalog/🗂️index/🔣️.json` (114 KB against 1 008 KB of definitions) holds every module's label, typology tree and preset labels and the 30 demo objects; `🗂️index/🟦️.ts` writes it. Definitions are parsed one by one when first needed: the geometry job prepares one object per step, so it parses at most one definition per step. A `request` needs only the module's fingerprint.
6. Consequences: `ModuleCatalogue::kinds()` replaces the public field; `has_definition` and `module_fingerprint` answer without parsing; `shipped_diagnostics` reports only definitions read so far. **A change to a definition or to the demo picks now requires `bun …/🗂️index/🟦️.ts`**; the bun test and the Rust law `the_shipped_index_carries_what_the_definitions_give` fail otherwise.

Checked: `bun test` on `🗂️index/🧪️tests/🟦️.test.ts`, 2 pass; `rustfmt` parses the changed Rust files. No Rust compiled or tested.

The two earlier copies of changes 1 to 4 in the shared tree `/Users/ueli/Documents/semio` (made before S26 existed, in `🧬️schema/…`: `📚️catalog/🧾️typology.rs`, geometry cache, picture rows, their tests, `🔁️transfer` tests) are still there; the merge must take S26 and drop them.

## Main thread after the table mounts (not changed)

CPU samples and trace of the old build (`PROFILE=1`, `TRACE=1`), two runs under load 9 to 11. The table mount is one task of about 235 ms: style recalculation 137 ms and layout 39 ms for about 1 900 elements, with JavaScript mostly in layout effects that measure (`getBoundingClientRect` and `offsetWidth` in the resizable panel group and the tab bar, `getComputedStyle` walks for introduction elevation). The later long task (590 to 1 100 ms) contains only about 30 ms of traced script and layout and about 200 ms of unattributed native time in the samples, so it cannot be put on React; headless raster under load is a likely share. No React change was made. To decide it, record the same window in a headed browser on an idle machine; if style and layout remain, the fix is fewer elements in the first table (virtualised rows), which belongs to the table component.

## Expected gain (estimates, not measured)

| | Now | Expected |
|---|---|---|
| `instance-open` | 0.7 to 0.8 s | about 0.1 s |
| first pool render | 1.9 to 3.3 s | 0.3 to 0.9 s (mostly lazy compile) |
| example load before the table (already in source) | about 2 s | gone |
| first row, local | 8.2 to 10.7 s | about 2.8 to 3.5 s |

Under 3 s is not certain, and the first pool render stays over 100 ms (baseline compile of the render code; next: LTO and `wasm-opt`, see `startup-dec26.md`). The job now parses the definitions and resolves the objects in the background, so mass, dimensions and pictures fill in over the following one to two seconds.

## To measure after the build

1. `SOURCING_TREE=/Users/ueli/t/s26 SOURCING_URL=… LABEL=after bun turn-log-boot-dec27.ts`: first row; `instance-open` and `surface-visible sourcing-pool` guest ms; no "Opening example" in the `dom` marks; largest guest turn of the geometry job (at most one definition parse and one object per step).
2. Time until the last mass cell and picture of the pool is filled.
3. Run the Rust tests of the catalog, domain, picture and curation crates.
4. Check that "Restock from catalogue" still adds the full stock (it now resolves all presets on demand: time it, and see that it still reports progress) and that a reload restores the kept document.

## Build of S26, 28 December (`:6393` against `:6391`)

Coordinator's first rows: old 8.2, 8.2, 7.5 s; new 6.5, 6.9, 7.6 s. Mine: old 14.4 s (machine busy), new 9.6 and 5.1 s. The spread follows the load (Rust builds were running), so compare turns within one run. Raw: `old-1.json`, `new-1.json`, `prof-new.json`.

| Step (guest ms) | Old (27 December run, 8.2 s) | New (`prof-new`, 5.1 s) | New, busy (`new-1`, 9.6 s) | With the change below (expected) |
|---|---|---|---|---|
| download, compile, instantiate (wall) | 1 080 | 1 213 | 1 093 | unchanged |
| app activation | 84 | 105 | 72 | unchanged |
| `instance-open` | 805 | 114 | 82 | unchanged |
| first pool render | 3 296 | 63 (+ about 200 in the turns before the patch leaves) | 17 (+ 100) | unchanged |
| first pool patch leaves at | 6.3 s | 2.4 s | 1.7 s | |
| `setActiveExample` + document load | about 1 000 plus the render rounds | about 1 500 in about 200 turns (2.6 to 4.8 s) | about 7 000 in turns up to 450 ms (2.1 to 9.0 s) | gone |
| first row painted | 8.2 s | 5.0 s | 9.5 s | about 3 s |

- **The demo is still loaded a second time.** S26 is built from BASE, which has no static-site skip at all (the one I cited on 27 December exists only in the shared tree; my "already in source" was wrong for S26). The boot step `bootBrowserDocument(exampleId, () => dispatchActiveExample(exampleId))` sends `setActiveExample demo`; the guest answers with `load-operation-document`, a 3 236-unit document load ("Loading document: 3228 of 3236" stays on screen).
- **What the shell waits for:** `useInitialExampleReadiness` shows a skeleton until restore-or-open-example, the baseline archive read, window configs and the publish have all finished. The rows are in the guest's patch seconds earlier.
- **Lazy compile does not dominate.** In `prof-new` the worker spent 1.55 s in wasm code of 2.8 s of guest time, so compile, GC and host calls together are at most about 1.2 s, spread over all turns; instance-open and first render together are under 0.4 s. A compile trace could not be taken: the repository's warden cancels the browser for memory while tracing.
- **`wasm-opt` experiment: not possible here.** `wasm-opt 130 --duplicate-function-elimination` on the 314 MB core, one process, utility priority, passed 6 GB within 25 s and was cancelled by the warden (`warden.log`: 5 995 MB). `-O1` or `-Os` need more. No result on boot time; it needs a machine with more memory.

### Change

`setActiveExample` returns nothing when the document already equals the example (`✏️editor/🎮️commands/🎬️set-active-example/🦀️.rs`). Test added beside it; the laws that loaded the demo into a fresh app curate one object first (`✏️editor/🧪️tests/🧬️app/🦀️.rs`, `🪧️pane-smoke/🔬️law/🦀️.rs`). Uncompiled; `rustfmt` parses them. Restoring a kept document is untouched.

### To measure

`Opening`/`Loading document` gone from the `dom` marks; no `load-operation-document` effect at boot; first row; picking "Demo" after a change still reloads it; "Undo" right after start has nothing to undo. Remaining after that, largest first: core download and compile (about 1.1 s, needs a smaller core), then the boot chain after the first patch.
