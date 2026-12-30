# 🧭️ Journey lane: browser harness for the batch-2 editor (2026-12-24)

`T` = this ticket folder. No sweep has run against a served editor yet: no address has been announced, and nothing was built.

## Features against the source

"In source" means the code path and a visible control exist in the tree (batch 2 is applied: `🗑️generated/batch-backup/record.json`). Read, not run.

| Feature | In source | Sweep that covers it |
| --- | --- | --- |
| Character selection, copy (keys and button), markup by drag | yes | `sweep-batch2` `selection` |
| Signature validity (Signatures panel) | yes | `signatures` |
| Signing a document | **no**: `🔏️signature/🖊️signing` is behind the off-by-default feature `signing`; no `sign-document` action is registered | none |
| Freehand ink by pointer | yes | `ink` |
| Crop by drag | yes | `crop` |
| Headers, footers, page numbers, Bates (`{bates}` token), watermark | yes | `stamps` |
| Two-page view, cover | yes | `spread` |
| Presentation | yes, without fullscreen (application chrome stays) | `present` |
| Context menu | yes, React host only | `menu` |
| Remembered page position | **no**: the view is transient; no `LocalWindowConfigStore` in the shell | none |
| Shortcut help (F1) | yes | `shortcuts` |
| Font upload | yes, `.ttf` only, whole file embedded | `font` |
| Page labels | yes, inspector prefix field | `labels` |
| Bulk image extraction | **no**: only "Save image" for one selected image | none (single image: `sweep-content` `images`) |
| Close document | **no** command in the standalone pane | timings measure "replaced by another file" instead |

## Changed

- Pending fixes: the Details step scrolls the virtual tree before looking (`reveal` in `journey-kit.ts`); the page row focus ring is checked after ArrowDown, ArrowUp; phone and tablet select the page by its tab id; `firstPaperBounds` needed no further change and is still not rerun.
- `sweep-batch2.ts` (11 flows, en and de) with `batch2-oracle.py` (fixtures; pymupdf, pypdf, openssl checks).
- `sweep-timings.ts`: 3 pages (20 KB), 120 pages (0.8 MB), 30 noise-image pages (36.5 MB): open, first page, page turn, zoom, edit to paint, save; renderer resident memory empty, opened, paged, replaced. Numbers go to `TIMING` lines in the log and to `journey.json`.
- `sweeps-served.sh` runs `batch2` and `timings` first by default.

## Dry runs (ran)

- `typecheck-sweeps.ts`: tsc exit 0, no diagnostics.
- Fixtures generated; openssl gives the expected verdict for the five signature files.
- `oracle-selftest.py`: highlight, ink, crop box, stamps, labels, font and copy checks each accept a pymupdf-edited file and refuse the untouched one.
- `sweep-batch2`, `sweep-timings`, `sweep-experience`, `pdf-pane-journey` load (an unknown step name, no browser launched).

## Inferred, to confirm on the first served run

- DOM access to declared controls by `data-ui-node-key`, and `aria-pressed` on the presentation toggle.
- Clipboard permission for the served origin; `mod+c`, `PageDown`, `mod+=`, `mod+0`, F1 and Shift chords reaching the shell after blur.
- Marker colours read back exactly from the canvas; `at()` maps points from the marker square.
- Static site: the descriptor `/🔌️plugin-modules/📘️stdio-pdf/🔣️.json` and the ready beacon are served as by the dev server.

A first failure of a new check can be the check. Look at the screenshot and the saved file before calling it a product fault.

## Commands (from the repo root)

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END'
export PDF_PANE_URL='http://127.0.0.1:6261/'        # or the dev server address
sh "$T/sweeps-served.sh" <tag> batch2               # likewise timings, experience, content, annotations, document, views-history, controls, production
sh "$T/sweeps-served.sh" <tag>                      # all of them
```

The full journey, and single flows:

```sh
export SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea" SEMIO_LANGUAGE=en PDF_ACCEPTANCE_PYTHON="$PWD/$T/🗑️generated/oracle-venv/bin/python"
PDF_JOURNEY_OUT=journey repo "$T/pdf-pane-journey.ts"                    # or: details-en details-de a11y-en a11y-de
PDF_JOURNEY_OUT=one repo "$T/sweep-batch2.ts" ink-en crop-en             # <flow>-<en|de>
```

`production` still needs its `heavy-100mb` fixture (`production-oracle.py fixtures "$T/🗑️generated/fixtures/production"`).

## Persistence, removal and wave 3 (added later the same day)

| File | Runs against | Covers |
| --- | --- | --- |
| `sweep-persistence.ts` | the first static site (needs `browser:data`, not the dev server) | local file opens; reload; A then B then reload, open A; delete with confirmation; two tabs; stale tab banner; corrupt archive |
| `sweep-removal.ts` | the first build | deleted picture stays or goes and the note says so; "Remove hidden information" removes its bytes; Save after redaction timed up to 300 s |
| `sweep-wave3.ts` | a wave-3 build | page and zoom memory; full screen and keys; five photographs (preview, identical bytes, undo, redo, reload); images and page groups as ZIP; comparison; alt text; Hebrew and Arabic; certification levels 1 to 3; `/#FF` image name |

- `wave3-fixtures.ts` writes photographs with sharp (large JPEG 6.7 MB) and calls `wave3-oracle.py` for the rest.
- `sweep-content.ts` extracts a single page group, which still arrives as a PDF; it now also requires the `.pdf` name. The ZIP case is in `sweep-wave3` `extract`.
- `run-first.sh` runs the first static site's sweeps in order.

Ran: tsc on all sweeps, exit 0; `wave3-selftest.py`, 15 checks accept and refuse as intended; openssl verifies the three certified fixtures; all three new sweeps load; `sh -n` on both runners.

Inferred, not run: the browser-documents band, IndexedDB layout and labels are read from the live TypeScript; wave-3 control ids, window names and ZIP names are read from the wave-3 patches and were found again in `WAVE-3/integrated/wave3.patch` (searched, not applied or run); opening "Compare" and "Accessibility" by dragging from the display panel's Windows tab; muting `BroadcastChannel` makes the first tab stale only if the announcement is posted from the page, not from a worker; `cancel-placement` leaving presentation sets the toggle to `aria-pressed="false"`.

Expected from reading, to be confirmed: photos report says a large PNG is not decoded for page pictures, but the canvas preview is what these checks read; a normal Save of an opened file keeps a deleted picture's bytes.

Order for the first static site:

```sh
PDF_PANE_URL='http://127.0.0.1:6261/' sh "$T/run-first.sh" first        # a second argument restarts at that stage
```

Then, not in the runner: `sh "$T/sweeps-served.sh" <tag> content annotations document views-history controls production`.

## Old modules on 6261 (run)

| File | Open | First page | Page turn | Zoom | Edit to paint | Save |
| --- | --- | --- | --- | --- | --- | --- |
| 3 pages, 20 KB | 5.7 s | 6.5 s | 1.2 s | 0.5 s | 0.55 s | 38.8 s |
| 120 pages, 0.8 MB | 18.7 s | 20.5 s | 1.8 s | 0.6 s | 0.9 s | 40.8 s |
| 30 image pages, 36.5 MB | refused after 193 s: `WorkLimit: retained clone byte progress overflow` | | | | | |

Renderer memory (`probe-memory.ts`, `🗑️generated/mem-vmmap`), MB:

| Phase | RSS | Physical footprint (peak) | malloc | wasm linear | V8 | partition_alloc |
| --- | --- | --- | --- | --- | --- | --- |
| boot | 1312 to 1386 | 746 (1.3 GB) | 419 | 109 | 61 | 66 |
| 3 pages open | 1872 | 927 (1.5 GB) | 466 | 177 | 73 | 66 |
| 120 pages open | 940 | 1.0 GB (1.7 GB) | 472 | 276 | 77 | 67 |

- About 345 MB of the RSS is Chromium's own code (`__TEXT`), which the footprint does not count. The footprint is roughly the sum of the allocators. `performance.memory` sees only the page's JS heap (38 MB).
- malloc is the largest part and hardly grows with the document. Inferred, not measured: it holds the PDF component's module (311 MB uncompressed, 289 MB of code; 44 MB compressed).
- The long file logged guest memory at 437 MB, 81 % of its 512 MB budget.

Sweeps on the old modules were stopped partway on purpose. Confirmed wrong checks, fixed: multi-line text field not read (`sweep-content`), save traces counted as console errors, `file-open-unreadable` notice not recognised. Not judged, to be read again on the new build: structure insert, remove, replace canvas change; images and clipboard rows not found; `create` with no download in 90 s; document `set-info` family and `set-page-mode`.

## New build on 6262 (prepared, not run)

`sh "$T/run-new.sh" list` prints 39 stages; `sh "$T/run-new.sh" new <n>` runs one, `sh "$T/run-new.sh" new` all. Each goes through `run-one.sh` (starts above 45 % free memory, stops below 35 %). No console line is excused.

Adapted: `sweep-boot.ts` (no panic, painted page, Open offers only PDF, no viewer); the role-switch check runs only where a viewer exists; new checks for an uncommitted title and reopening by last use. No sweep reads the stored format of pictures.

## Dense documents (prepared, not run)

`sweep-dense.ts`, stages 11 to 14 of `run-new.sh`, English only: one page with 10,000, 25,000 and 50,000 paths, 5,000 bookmarks, 2,000 comments, a page of 200,000 characters. Per file: opens; page compared with pdf.js in 6 pt cells (`dense-reference.mjs`); zoom, page turn, edit, save (read by `dense-facts.py`); no `actor-poll.terminal`; times and renderer RSS. A page that is incomplete passes only with a visible sentence or notice saying so; the outline and comments must reach their last entry or say they stop.

Ran: fixtures generated, pdf.js renders all six, the saved-file check accepts an edited copy and refuses the unedited one, the sweep loads. Inferred: the limits the stage looks for (8 MiB surface, 20,000 thumbnail layers, 4,096 outline entries) are from the coordinator's reading; the wording pattern for "says so" may miss the product's sentence, so read the screenshot and `said` before judging a failure.

## Timing sweep check fixed (2026-12-25)

`sweep-timings.ts`: `shown(page)` accepted any page with the same marker colour (the four colours repeat every four pages), so `lastPage` and `backToFirst` passed on an intermediate page and the script went on with page turns still queued. It now also waits for the page count line `<page> of <pages>`. `editToPaintMs` 60049 and part of `saveMs` 30687 of run `new-9` were measured behind that queue (inferred). `probe-long-edit.ts` shows what the page canvas holds over time. Not rerun since the fix; typecheck not run.
