# 🏁️ Steps once the draw libraries compile (coordinator, 2026-12-22)

1. Browser proof first (agent ab271330079d79826): re-describe draw, guest build, start `draw-react-source-cut`, first walk, EN and DE.
2. `python3 -I 🧪️apply-test-target-edits.py` from this folder (its `--check` first), then compile the draw test targets, then `repo test-rust` for the draw crates (`🧪️test-target-repair-dec22.md`).
3. Record on unchanged code, each only after its neighbouring tests pass: `record_persisted_encodings` (once, `--ignored`) and the PDF digests (`SEMIO_RECORD_PDF_DIGESTS=1`, see the top of `📖️pdf-export.md`), Rust and TypeScript.
4. Prepared fixes of existing faults: image types on paste and drop (`🖼️large-content.md`), operands of boolean groups (`🪡️path-operations.md`).
5. Tell both child sessions that phase B may start; register their new crates in one go and regenerate the lock (`📦️new-crates-colour-export-view.md`).
6. Lift the hold on TypeScript test runs; run the collected files of both sessions.
7. Schema batches in the order of `🧭️schema-order-dec22.md`.

## Added 23:52

- Boolean operands (a048ca7313a2124d7): rule accepted. A reference to a missing layer is not an operand; delete and cut rewrite the affected Booleans in the same edit; a locked one refuses. Two edits (clipboard job, TS scene splice) are re-read before applying.
- PDF digests: arc and conic bytes depend on `sin`, `cos` and `atan2` of the runtime. Before the record counts as a fixture for every platform, compare one recording from macOS with one from Linux or Windows. If they differ, the writer should round coordinates before printing, not the test loosen its comparison.
- TypeScript files waiting for the joint run: `🧪️pending-ts-tests.txt`.
- Export notices (`📢️plan-export-notices.md`): accepted as a batch of its own after the new export formats compile; a notice never fails a download, at most eight codes, localized labels.
- Dropped or pasted files: one operation per action with the list of files, one edit at the end; no transaction across commands.
- Shared PDF and EPS geometry (`📐️scope-geometry`): agreed by the PDF owner. Resume a3a3576a60ee14d2c when the digests are recorded and the module is mounted in the export crate.

## One shared plugin-framework batch (decided 2026-12-23)

These changes all rebuild the plugin framework, so they land together, once, in phase B, after the features that need no framework change are mounted and compile:

1. Job progress (`🧵️plan-job-progress.md`): repaint limit, stage and total, Escape to cancel. Owner: draw-paths-tools.
2. `finish(&mut self, context)` and ids to select for file streams (`📚️plan-batch-files.md`). Owner: draw-colour-export-view.
3. Notices on finished exports (`📢️plan-export-notices.md`). Owner: draw-colour-export-view.

The draw-only step of the job progress is dropped: without the repaint limit it could paint the canvas after every job step. Job progress lands in two parts: web and repaint limit in this batch; the native app (pause and continue inside one exchange) as a part of its own afterwards, so that its open assumption does not hold up the rest.
Each owner lists the framework files it changes; where lists overlap, draw-paths-tools edits first. All implementers in other plugins change in the same batch.
- PNG export above about 5.5 megapixels is refused today (calculated, not run). Decision: reserve step by step, limit the bytes actually written, encode in bands; 3840 × 2160, 7680 × 4320 and A2 at 300 dpi must work. Owner: draw-colour-export-view, with the export route. Check 3840 × 2160 in the browser proof.

## Added 2026-12-23, framework batch

4. Jobs that survive edits by others (`🔀️plan-import-rebase.md`): a job declares nothing, additions only, or named source layers. Owner: draw-colour-export-view; existing path jobs a048ca7313a2124d7, new path operations draw-paths-tools, images ade985947885aad60. If it is not ready with the batch, it lands right after it.
5. `fault_notice` accepts one nested notice code (one level, known codes only).

Multi-user proof afterwards: user A runs boolean, outline and a PDF import while user B draws all the time; all three must finish.
- Large raster exports: encoders by draw-colour-export-view (`🏔️plan-large-raster-export.md`), painter in bands by a38dfb3755ffdd9a3 (`🎨️effects-rendering.md`). First test: does 3840 × 2160 PNG work with the unchanged code?
- German texts use "ß" (as in the rest of the app): `python3 -I apply-german-spelling.py --check`, then without `--check`, in the same batch as the test-target edits.

## Change after the review of the store edits (2026-12-23, `🔎️review-store-settling.md`)

Item 4 of the framework batch (jobs that survive edits by others) leaves that batch and lands in three steps of its own:

- A. In the framework batch: only the declaration `depends`, with `Nothing` honoured (exports never go stale). No store change.
- B. Store repairs, each with a failing test first: ingest while causal seeds are reserved (panic), an error after the first commit write (visible but marked unpublished), one author's edit arriving as one atomic group at every participant (`🧾️hub-atomic-groups.md`). Owner aae0e2f3a9f80a185.
- C. Settling and take-back (contract version 3), after B, only when every finding of the review is answered and the reviewer agrees. Owner draw-colour-export-view.

Until C, imports and path jobs behave as today.
- Document copies, steps 1 and 2: `python3 -I 🧩️prepared-copies/apply.py check`, `bench`, run the benchmark (`copy_bench`), `apply`, run it again. After the recorded bytes, before phase B of the child sessions if the tests are green by then, otherwise after it. Real memory bounds in draw's store preparation stay open until step 4 (they would block every edit from a few hundred path layers).
- Apply early, before the band painter: the Rust blur and shadow filter refuses effect regions above about 1024 × 512 pixels in native PNG export (a38dfb3755ffdd9a3, `🎞️banded-painter/`). 3840 × 2160 PNG cannot work today (33 MB reserved at once, 16 MiB per turn); no separate test of the unchanged code is needed.
- WebP and GIF export are mounted only once their arrays are paged (or large buffers can be released): today they break the limits per turn even for small images. JPEG and PNG go first.
- Step B, `🩹️step-b-store-repairs.md`: the panic on ingest during a reserved commit can hit a draw user today (by reading). Apply E1 to E5 right after the first single-user browser proof and before any walk with two users; first run the new test against the unchanged code to see it fail.
- Band painter (`🎞️banded-painter/🐍️edits.py <set> --apply`): `filter` first; `bands` with the export route; `close` only if blur cannot work with paged, rolling rows.
- Before phase B: `check-all-plans.py` (draw-paths-tools) must report no conflict between all prepared edits.

## Priority change (2026-12-23, 00:45): no lost edits

By reading: a finished drag or drawn shape disappears silently when another edit overtakes it; a pen path finished by Enter or double-click likewise. New order after the first single-user browser proof: test-target edits, recorded bytes, then E1 to E16 and D1 to D4 of `🩹️step-b-store-repairs.md` (before the child sessions' phase B), then `apply.py`, `apply-one-copy.py`, phase B, framework batch, atomic groups G1 to G6, step C, schema batches.
Two-user proof: user B edits all the time while user A drags, draws shapes, draws a pen path, types values and text; nothing of A may be lost.
- Pictures: undo of a shared picture (R-a to R-f), import (P1 to P4) and EXIF (X1 to X5) land together, `📚️plan-batch-files.md`. Some new tests fail on purpose until then. Transfer of picture data between participants is missing in the client: `🖼️picture-transfer.md` (ade985947885aad60). Images are not called finished before a second participant sees an imported photo.

## Work that needs a compiler (2026-12-23)

- Large drawings (afadb27e96d331104), order of scripts in `🧩️prepared-copies/`: `apply-bench` (numbers before), `apply`, `apply-one-copy`, `apply-depth`, then step 4 `apply-shared` (about 100 places by hand) and `apply-accounting`. After that the paged tables, `IdIndex` and tiles for 10,000 layers; none of it is written yet. Display and edit limits stay until then.
- Decoders for pack and DSL records have no cap on nesting found by reading: add one with a hostile fixture.
- Rust rolling painter (a38dfb3755ffdd9a3), against `🟦️rolling.ts` and `🔣️rolling.json`. Until then PNG and JPEG with blur or shadow above about 4 megapixels are refused with `drawing.export.raster-effect-size` (part of `bands`, needs a test).
- Native shell: `🧩️prepared-copies/apply-native-rerun.py` after the set `gestures` of `apply-multi-user.py`. Open: browser build of the wgpu shell, a later press overtaking a rerun in React, unsettled actions dropped without a notice when the app closes. Better in the long run: one rerun inside the plugin runtime for all shells.
- Line ends: `📬️commit/🦀️.rs` (store) and `♻️cancellation/🦀️.rs` (plugin framework) use CRLF. Every apply script reads and writes bytes, matches with the file's own line ends and converts inserted lines to them.
- Export output limit is 24 MiB per file: the 32 MiB download limit counts base64 text. A paged or binary download is a later step.
- Before every apply script: `python3 line-ends.py record`; afterwards `compare`, and `repair` if it reports files (run from the repository root).
- Step B as a script: `🧩️prepared-copies/apply-multi-user.py check | apply [store] [gestures] [groups]` (replaces the hand edits E, D and G in `🩹️step-b-store-repairs.md`; G1 is withdrawn, the grouping exists in the tree). D5 only after step A.
- `apply-multi-user.py` has two more sets: `catchup` (a frame never exceeds what a receiver takes) and `limits` (edits above 960 KiB or operations above 252 KiB are refused before the first write). `limits` is a safety net: apply it together with, or after, the work that makes large deletes, moves and imports small enough or uses the 8 MiB lane, unless a test shows silent loss without it.
- WebP and GIF are paged now (at most 1 MiB per block) and may be mounted with the export route, once the painter's set `bands` asks for bands for all raster formats. New crates for the root manifest and lock now include `semio-framework-pixels-pages`.
- Document copies, final order in `🧩️prepared-copies/`: `apply-bench` (numbers before), `apply`, `apply-one-copy`, `apply-depth`, `apply-index`; `apply-shared` and `apply-accounting` only after all of phase B, because the plans of the child sessions still add the old list type. Benchmarks: `copy_bench`, `budget_bench`, `bulk_bench`, `panel_bench`.
- Decision for draw-paths-tools: running commands are not told whether a drawing is shared; one size limit applies to every drawing (`🚚️large-edits.md`, item 4).
- Fonts: `fonts-shaper` (Libertinus Serif cannot be laid out today; the font is already offered), then `fonts-layout`, both with phase B; not `fonts-serif-safe`. Check in the first walk: does a text in Libertinus Serif fail today?
- List operations (`apply-list-operations.py`, 143 files, batch 0): apply only after the independent review (`🔎️review-list-operations.md`) and its fixes. `wide` and `limits` of `apply-multi-user.py` belong together with it.
- Fonts, order: `fonts-shaper`, `fonts-layout`, `fonts-fallback`. For the user to decide later: font files not in the repository (bold faces, Arabic, Hebrew, Devanagari), see `🔤️fonts-plan.md`; nothing is downloaded.
- List operations: review answered, script fixed (146 files). `ReplaceLayersStroke` and `ReplaceLayersFill` carry a paint plus `fields`, so layers keep their own widths. A drawing with more than 4,096 layers cannot delete at all today; the three limits are in `🚚️large-edits.md`, section 7, to apply with `apply-shared`.
- Guest build without the graph service: `repo ./📜️script.ts components describe draw --profile prototype --snapshot-root <cut>` (saves about 3 GB against `repo run workspace:components`).
- For draw-paths-tools when it wakes: `shared_drawing()` in `🚦️admit-edit` always answers `false`; with one size limit for every drawing this condition goes, so edits that are too large are refused before the work starts. The checker's last two sources are `list-operations` and `multi-user-wide` (batch 0).
- Joint check clean at 02:06. `apply-list-operations.py` has the set `after-step-c`, to run once step C is in.
- Pictures: private metadata must never leave the device; the test searches all stored bytes for a marker. Colour profiles (ICC) are ignored today: photos in Display P3 look less saturated; planned.
- `explicit-mutation-arms` goes in as the very first list after the recorded bytes (behaviour unchanged): from then on the compiler names every forgotten event.
- Shipped fonts on demand (`shipped-roots`): does not reach local documents and the native app yet.
- `picture-audit` (what the audit log of agent calls keeps) is NOT part of phase B: it changes an oversight log, is narrowed to real pictures (`🖼️picture-transfer.md`, last section), is out of `check-all-plans.py`, and waits for the user's decision; apply after `picture-metadata` and `picture-original`. `picture-shell-readers` and `picture-clean-paths` go in as planned.
- `picture-asset` stays `complete: false`; needs the compiler (ade985947885aad60). Photos up to 67 megapixels then work for baseline JPEG and normal PNG; progressive JPEG and interlaced PNG up to 16.7, with a notice.

## Replica: tests moved up (2026-12-23, 03:15)

The daemon (old binary, pid 31745) needs 1.5 to 17 minutes per turn, about 99 % in `publish`; incoming files wait (1,150 for hours), own changes took 86 minutes to leave. Our fix is written (a0e30c1bda4ecd438, blocker g1-m10-704). Its tests run as the first Cargo job after the guest build, before the draw test targets. A handover of the running daemon stays a decision of its own: it serves 23 machines; only with green tests, and the state (30 own puts held, a journal lost at 01:38) read first.
- Source budgets: a guest build refuses a crate above 262,144 bytes; host checks do not. Before applying the lists of phase B and every later batch, count bytes, files and lines per draw crate with the lists applied in memory, and split in time.

## Crate sizes before phase B (a048ca7313a2124d7, 2026-12-23)

With all lists of phase B applied, these crates go over a limit: `style` (46 files), `editor-commands` (33 files), `write` (101 % bytes), `read` (100 %); near: `editor-commands-2`, `editor-interaction`, `flow-draw`, `transform`. Proposed cuts are in that agent's report; check for cycles first. Do these splits after the first picture and before phase B, so that the first browser build does not take in more uncompiled changes. Counter for the state after phase B: `check-budgets-after.ts`.

Replaced (2026-12-23, 03:45): no replica work in the shared tree. g1-server holds the files of the replica until its landing (23 Dec 07:00, blockers g1-server-1294, 1296, 1301). Our fixes stay a patch in this folder; the mass-delete fault is reported there. No test rerun, no binary from this tree before the landing.
- `split-draw-crates.py check | apply` (eight new crates, not applied): after the first picture, before `explicit-mutation-arms` and phase B; it is the first source in the checker. Afterwards 57 crates, none over a limit.

## 🧹️ Unmounted leftovers in draw (found 2026-12-23 09:50)

- `🚪️io/🖼️image/🧬️blob/` and `✏️editor/🎮️commands/📥️import-image/🎟️reserved-image.rs` are mounted by no crate and use `semio_plugin::reserved_blob_pages`, which no longer exists. After the first walk: confirm that nobody works on them, then remove them.
- Language-neutral draw test hosts waiting for the joint run (imports and subject packages fixed 2026-12-23, not compiled): `🧪️pending-test-hosts.txt`.

## 🎨️ Colour crate taken out again (2026-12-23 21:53)

- `🧰️framework/Cargo.toml` named the member `🔨️modules/🖱️ui/🧬️contract/🎨️colour/📦️packages/🦀️rust` while its files had not reached the peers, which breaks their framework workspace. Member and lock entries are removed; the sources stay. Put them back together with the `colour-interface` list, after the files have arrived on the peers.
