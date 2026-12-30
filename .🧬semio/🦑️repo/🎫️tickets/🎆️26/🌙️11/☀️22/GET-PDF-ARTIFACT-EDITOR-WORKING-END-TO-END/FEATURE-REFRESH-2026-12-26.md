# PDF feature refresh

Source inspection against the 2026-12-23 audit. An authored path is not a fresh served-browser proof.

| Feature | Current entry and implementation | Evidence and limits |
| --- | --- | --- |
| Facing pages | Navigate and Find → Two pages, `🖼️page/🧭️view-controls/🧰️tool-rows/🦀️.rs:56`; `toggle-spread` is a view intent in `🔭️view/🎬️actions/🦀️.rs:65`. | The old missing row is stale. `sweep-batch2.ts` contains bilingual spread journeys; this audit did not locate a current passing result. |
| Presentation | Navigate and Find → Presentation, tool rows :58; `toggle-presentation` at view actions :67. | `🗑️generated/new-15/journey.json` records an English pass for fullscreen, navigation keys and Escape on that historical build; no current bilingual proof established. |
| Crop drag | Navigate and Find → Crop pages, tool rows :54, arms crop tool at view actions :59. | Implemented path; bilingual crop journey is authored in `sweep-batch2.ts`. Historical inspector crop-box apply/undo/redo passed; that is not proof of pointer drag on the current build. |
| Freehand | Navigate and Find → Draw freehand, tool rows :53, arms ink at view actions :58. | Pointer journey is authored in `sweep-batch2.ts`; historical annotation creation passes do not by themselves prove pointer path. |
| OCR | No OCR action or recognizer was found in the current PDF page editor source. | Still missing in inspected scope; no served OCR proof. |
| Comparison | Open Compare window → Compare with PDF, `🗂️panels/🦀️.rs:59,239`; picker dispatch at `🎬️actions/🦀️.rs:349`, comparison implementation `🆚️compare/🦀️.rs`. | Authored `sweep-wave3.ts` compare flow. `🗑️generated/new-17/journey.json` records a historical `compare-en` failure; do not infer current cause without rerun. |
| Headers, footers, numbers, watermark | Navigate and Find stamp controls, including page-number button `🧰️tool-rows/🦀️.rs:89`; operations in `🔖️page-stamps/🦀️.rs`. | The old automatic-stamp missing row is stale. The recent wide journey verifies 200 numbered pages before reload; post-reload workflow is separately failing. |
| Font upload | Select text → Object → Use a font file, `🔎️inspector/🦀️.rs:143`; picker `🎬️actions/🦀️.rs:337,499`, font admission `🖱️object-edits/🦀️.rs:185`. | TrueType path exists. Historical `large3` and `s6-font` journeys failed large-font reload; do not generalize to all font imports. |
| Signatures | Signatures window → Check signatures, `🔏️signatures/🦀️.rs:15`; view action :46. | Existing-signature inspection is mounted, with integrity separate from trust. Local certificate signing remains unmounted; `SIGNING-WORKFLOW-OWNERS.md` identifies custody and bounded-work gaps. Historical `new-17` certification tests failed, not a current validity verdict. |

No builds or browser runs in this review. Paths are relative to PDF 1.7 base `✏️editor` unless marked as ticket output.
