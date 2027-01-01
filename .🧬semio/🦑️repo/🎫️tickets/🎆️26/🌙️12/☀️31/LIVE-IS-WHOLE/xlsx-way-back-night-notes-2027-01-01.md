# XLSX: what would have to go back, so that it compiles without g1-m11's other half

Asked by the coordinating session on 1 January, 02:20, as an alternative for midday. A stage is to be PREPARED, NOT LANDED. Nothing on g1-m11 is touched.

**Gaps on live** (both callers sent by g1-m11 on 27 December, 16:34, and again on 28 December, 04:20):
- 🧵️retained-source/🦀️.rs (1b59404c; before it 63d4d340): re-exports `native_source`. The module is only on g1-m11 (f958d00c).
- 🎮️commands/numeric-reference-lookup.rs (d3484b4f; before it c21264f4): calls `advance_with_epoch` of reference-literal.rs. That method is only on g1-m11 (a stage folder of change-sets names it in that file). Already c21264f4 has the call, so the text to go back to is the one before 27 December, 16:34.

**Size** (journals since 27 December, 04:35): 237 files of XLSX were sent by machines. Who sent the last text of each: g1-m11 147, g1-m10 41, g1-m22 36, g1-m15 5, g1-m16 4, g1-m01 2, g1-m21 1, g1-m07 1. g1-m11 sent 67 files from 27 December, 16:00 on; after it others changed 5 of them:
- 🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs: g1-m22
- 🧱️base/✏️editor/🔎️find/job.rs: g1-m15
- 🧱️base/🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs: g1-m22
- 🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/🦀️.rs: g1-m22
- 🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs: g1-m22

**So** the two callers alone will hardly do: d3484b4f also brings `advance_with_owned_epoch`, and others may call it. A return of the whole folder would undo the work of several machines.

**Plan for the morning:**
1. Wait for play's trial: XLSX of the commit 50d29c53c11 (27 December, 04:35) in its own source. It shows whether the rest gets by with the older surface.
2. From live: put the two callers back to their texts before 27 December, 16:34; let `semio-s-artifact-stdio-xlsx-base-commands` compile; take back only what the compiler then names, and only texts of g1-m11 from 27 December, 16:00 on that nobody has changed since. Where somebody has, stop and ask.
3. Hand in: each file with its sum now and then, who sent it, who built on it, and the compile.

**Limit:** texts of g1-m11 that were never sent are not used for anything (coordinating session, 1 January, 02:16). Texts that were on live before, and g1-m08's, may be tried.

**To keep in mind** (change-sets, read before that word): on g1-m11 `advance_with_epoch` is defined in ✏️editor/📖️worksheet-read/reference-literal.rs, a file live does not have. The author seems to have moved that part into worksheet-read, so more callers of the same move may be on live.

**First trial** (play's source of 31 December, 17:00, g1-m07, 02:05 to 02:09): with g1-m08's text of retained-source, worksheet-source passes; commands is red with one error, `advance_with_epoch`. Cargo stopped there, more may follow.

**02:43, over live with the function for semio-plugin and g1-m08's two files (whole-45-xlsx, g1-m07):** semio-plugin, worksheet-source and commands built. Two more gaps, 3 errors:
1. ✏️editor/📚️workbook-source: 🦀️.rs:8 (b7bad0ff, g1-m11, 27 December, 16:34) re-exports from `semio_s_artifact_stdio_xlsx_base_workbook_selection`; the manifest does not list it. workbook-selection does not depend on workbook-source, so the line makes no circle by its own list.
2. 📌️worksheet-pin/open-link.rs:7 and open-link-source.rs:5, and by reading 👁️viewer/…/link-preview.rs:8, use `inferences::hyperlink` (STRICT_HYPERLINK, TRANSITIONAL_HYPERLINK, Area, area, LinkPreviews, previews). Nowhere on live, never in git. Only with the author on g1-m11, or the three callers go back.

Target for the midday decision: g1-m08's two files, the manifest line, the three callers of the link feature back to what was there before.

**02:58, the allowed trial with g1-m11's link module (whole-48-xlsx, g1-m07):** three files of g1-m11 (aa017791, ea43983b, d4bd4900), three lines of this session on live's text (workbook-source's manifest: workbook-selection; the model's manifest and root: the link crate and its re-export), g1-m08's two files. hyperlink, model, workbook-source and worksheet-pin BUILT. Next gap, 4 errors, one crate: ✏️editor/🧮️workbook-formulas/workbook-inert-owner.rs:81 to 103 calls `acknowledgement_pending` and `retirement_source`, which WorkbookEntryContinuation does not have on live. Both are in one unsent file of g1-m11: 🧮️workbook-formulas/workbook-continuation.rs (102c9059c90e). Not used. What lies behind is not known; semio-s-artifact-stdio-xlsx-base was not reached. Folder and stage deleted, log kept.

## The one trial with g1-m11's XLSX folder (03:28): does not compile

Allowed by the coordinating session, 03:05, once. 844 files (669 new, 175 over live; 2 left out because their text was once on live; 1 where live is younger: the workspace's Cargo.toml). whole-51-xlsx, g1-m22, 205 s: RED, 7 errors, 2 crates.
- semio-s-artifact-stdio-xlsx-base-snapshot-model: `super::super::inventory` not found (💡️inferences/📘️workbook/worksheet-print.rs:6). Compared: folder and g1-m11 have the same text in this file, in workbook/🦀️.rs and in the crate's root, so it is so there as well.
- semio-s-artifact-stdio-xlsx-base-print-pdf: 6 errors, asks for functions of the PDF writer live lacks. CORRECTED 03:34: they ARE on g1-m11, unsent (📖️pdf/…/📝️writer/🦀️.rs 7fb729cb and 🧱️bootstrap.rs, 31 December, 21:54). So these six come from the limits of the trial, which took the XLSX folder only, and say nothing about whether the work is finished.
semio-s-artifact-stdio-xlsx-base was not reached. Folder and stage deleted. NO SECOND TRIAL. The way back is the answer until the author is ready.

**What the paper for midday must hold** (coordinating session, 03:33): which files go back; what each author loses, the five files others changed since included; that g1-m11's own files stay; a compile of XLSX plus two of the 14 components with it.
