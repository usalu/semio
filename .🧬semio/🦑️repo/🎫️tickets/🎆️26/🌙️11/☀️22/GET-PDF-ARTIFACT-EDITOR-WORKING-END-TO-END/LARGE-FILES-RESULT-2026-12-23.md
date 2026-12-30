# 📏️ Opening PDFs: robustness and the 100 MiB ceiling, 2026-12-23

Paths: `R` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`. Logs are in `🗑️generated/cargo/`.

## Proven by a run

`lf-all3` (PDF workspace, debug, `component::controlled`, `controlled_real_world`, `images::tests`, `media_route_opens`, `registered_pdf_over_the_output_ceiling`) and `lf-value` (`semio-framework-value-paged`).

| What | Run | Result |
| --- | --- | --- |
| Deferred constructs open through the stepped reference phase, equal to a cold decode, with progress and cancel midway | `lf-all3`, mut-family-11 | pass |
| Corpus opens like a cold decode, including the catalog `/Version` rule | same | pass |
| Malformed sweep: opens or is refused, never stalls, including the two page-tree cases that failed before | same | pass |
| Output beyond the ceiling is refused early; the ceiling arithmetic matches its boundary table | same | pass |
| The save route refuses an over-ceiling file with the ceiling message | `lf-all3`, save-route | 1 pass |
| Lifter, reference-cycle and image laws | `lf-all3`, testkit | 21 pass |
| Shared stream bytes: clone by reference, copy on write, pages retired once | `lf-value` | 9 pass |
| TypeScript side reads the ceiling from the law | `bun test natural-source-exchange.test.ts natural-source-limits.test.ts` | 24 pass |
| Small turn fuel 4096 and 1024 | `lf-all3`, natural-route | opened |

### 100 MB measurement

```
SEMIO_PDF_LARGE_PAGES=33 /usr/bin/time -l <mut-family-11 test binary> --exact mirror::standards::v1_7::subsets::base::io::import::component::controlled::tests::a_large_image_file_opens_and_is_measured --nocapture
```

103,823,645 bytes, 33 pages, 211,992 steps, 22,509 ms stepped decode, 114,702,476 output bytes, snapshot clone 15,920 ms, maximum resident set 458,489,856 bytes. Debug profile, one other cargo build running. This is the decoder alone: no archive, no editor, no wasm guest. It was measured before stream sharing and before the guest-budget cap; under the cap a file of this size is now refused, and it has not been measured again.

## Changes

- Source ceiling 100 MiB in `natural-source-limits.json`; Rust and TypeScript read it.
- Typed output cap: `min(max(32 MiB, 4 × source), (budget − 2 × source) / 2)`, budget = guest refusal ceiling − stack − 64 MiB. The refusal is in English and German. The two copy counts are estimates, not measured in wasm.
- Cold and stepped readers share the catalog and page-tree refusal; `declared_version` is the later of header and catalog `/Version`.
- `PagedBytes` can be shared by reference count; the importer shares stream bodies when it publishes. Owned clones copy whole pages.
- Save hands whole custody pages to the output (now owned by the save agent).

## Not working

- **The 100 MiB goal for image-heavy files.** Under the cap, a 99 MiB source gets about 82 MiB of output and image files need about 1.1 × their size, so they are refused above about 86 MiB.
- **Small turn fuel 512 and below** (`media_route_opens_a_pdf_under_every_small_turn_fuel` fails). 512 and 256 never settle; 192 and 128 stall at intake; lower fuels do not run. The decoder is not the loop: its call trace printed the first 24 of every 4096 calls and never reached call 4096 while the host ran 118,673 turns. The next suspect is the job after the decoder (Pack export under `with_original_work_loan`), unproven; it needs a trace in the job. A browser turn grants 50,000,000 fuel afresh, so this needs every turn to be left with 512 or less.
- Image pixels (`packed: Vec<u8>`) are still copied on clone.
- Damaged cross-reference or encrypted-without-password files still decode in one step: no progress, no cancel.
- Archives with members above 4 MiB are still refused on reopen.
- First page early: designed (`PREVIEW-CHANNEL/`), not implemented.

## Unproven

- Save through shared pages has no end-to-end run here (save agent owns it).
- The `WorkLimit` record-cursor test in the framework (`borrowed_projected_pack`) never ran.
- 100 MiB inside the 512 MiB wasm guest, the 128 MiB archive and the browser.
- The trace print was removed after `lf-all3`; only a syntax parse ran on that edit.
