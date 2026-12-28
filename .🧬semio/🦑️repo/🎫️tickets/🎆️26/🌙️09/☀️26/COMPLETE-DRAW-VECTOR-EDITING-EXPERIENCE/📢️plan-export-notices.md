# 📢️ Plan: typed notices on a successful export (agent eps)

Accepted by the main session. Lands in the one shared plugin-framework batch of phase B, **after** the export formats are mounted. EPS ships first with the fixed sentence in the export description.

## Framework files this plan changes

One batch with `🧵️plan-job-progress.md` and `📚️plan-batch-files.md` (`🏁️after-clean-libraries.md`). `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

| File | What | Step |
| --- | --- | --- |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📤️serialization/📦️owned/🦀️.rs` | `OwnedSerializerOutput.notices`, new `OutputNotice` types | 1 |
| `P/📜️declaration/🎞️media/🦀️.rs` | `ArtifactDownloadOutput.notices`, new `ArtifactDownloadNotice` | 2 |
| `P/🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs` | queue `download_notices`, birth table | 3 |
| `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | download arm hands notices to the queue | 4 |
| `P/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | `take_typed_operation_effect`, two has-work checks | 5 |
| `P/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs` and `…/🧺️empty-backings/🦀️.rs` | close without a fault | 6 |
| `P/🧪️tests/…-part-4/🎞️host-events-media-cancel-and-download-seam/🦀️.rs`, `P/🧪️tests/…-part-3/📍️retained-operation-close-and-checkpoint/🦀️.rs` | tests | Tests |

Steps 7 to 9 change only draw. Every constructor of `ArtifactDownloadOutput` and `OwnedSerializerOutput` in other plugins must be searched before the batch; not done yet.
**Overlap** with `🧵️plan-job-progress.md`, compared by file name on 2026-12-23: none. That plan cites `📬️typed-operation-unit` as evidence but does not change it. Compare again right before the batch, both plans may still move.

## Open first

- Nothing here is edited, compiled or run. Anchors were read on 2026-12-22/23; types marked "new" do not exist.
- Unverified: that the host keeps calling `take_typed_operation_effect` while only a notice is waiting (the plan adds the queue to both has-work checks); the `RetireOwned` support of the new types; whether any test asserts exact receipt or `size_of` values of `ArtifactDownloadOutput`.
- The new queue needs a row in the birth table of the instance components. That table is index-based; whoever adds it must read it as a whole. I give anchors, not replacement text, for it.
- Severity cannot reach the shell: `Effect::Notify` has only `message`, and every `notify` is shown as `"warning"`.

## Rules

1. **A notice never costs the export.** No branch below returns a fault. A notice waits until the host takes it; the download completes regardless.
2. **Closing the app** drops waiting notices, without a fault.
3. **Bounds:** one notice per code with a count, at most eight codes per export (a ninth is dropped), codes are `&'static str` from the writer, so no text from the document can enter.
4. **Language:** `LocalizedLabel`, as the fault notices use. No `german: bool`, no default language.

5. **One message per export.** All sentences of an export are joined into one notification, in the order of the table below; never several toasts.

## The channel

PDF and SVG import return `Emit { effects: [Effect::Notify] }`. Export ends in `CompleteDownload { download, ephemeral }`, which has no effects, and a command cannot complete twice. The notices therefore travel inside the download owner, wait in a queue of the instance, and leave through `take_typed_operation_effect`. The shell already handles `"notify" in effect` (`⚡️host-effects/🟦️.ts`) and renders it in `ShellHost/🟦️.tsx` `NoticeStack role="status" aria-live="polite"`, so screen readers announce it.

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `S`, `E` as in the ticket brief.

### 1. Serializer output: `…/🔨️modules/🚪️io/📤️serialization/📦️owned/🦀️.rs`
New, before `/// 📄️ Original formatter pages and contiguous output close through their genuine typed owners.`:
```rust
/// 🏷️ A language-neutral notice code; only program text can name one.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OutputNoticeCode(pub &'static str);
semio_framework_value::artifact_retire_leaf!(OutputNoticeCode);
/// 🚦️ How much one export notice matters.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OutputNoticeSeverity{Info,Warning}
semio_framework_value::artifact_retire_leaf!(OutputNoticeSeverity);
/// 📢️ One thing a finished export tells the person, and how many times it applies.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct OutputNotice{pub code:OutputNoticeCode,pub count:u32,pub severity:OutputNoticeSeverity}
/// 🧮️ Most codes one export reports.
pub const OUTPUT_NOTICES: usize = 8;
```
- `pub struct OwnedSerializerOutput {` gains `pub notices:Vec<OutputNotice>,`.
- `pub fn empty()->Self{Self{pages:Default::default(),contiguous:Vec::new()}}` gains `notices:Vec::new()`.
- New method in `impl OwnedSerializerOutput`:
```rust
/// 📢️ Adds to the notice of this code; a ninth code is dropped, never refused.
pub fn notice(&mut self,code:OutputNoticeCode,count:u32,severity:OutputNoticeSeverity){
 if count==0{return;}
 if let Some(held)=self.notices.iter_mut().find(|held|held.code==code){held.count=held.count.saturating_add(count);}
 else if self.notices.len()<OUTPUT_NOTICES{self.notices.push(OutputNotice{code,count,severity});}
}
```

### 2. Download: `P/📜️declaration/🎞️media/🦀️.rs`
- New, before `/// ⬇️ Segmented action output retained by the live app until the host takes every chunk.`:
```rust
/// 📢️ One localized notice published with a download.
#[derive(Clone,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct ArtifactDownloadNotice{pub message:String}
```
- `pub struct ArtifactDownloadOutput {` gains `pub notices: Vec<ArtifactDownloadNotice>,`.
- `Ok(Self { filename, mime_type, encoding, chunks, media_export_handle: None,media_export_metadata:None })` and `*receiver=Some(Self{filename:String::new(),mime_type:result.mime_type,` gain `notices: Vec::new()`.
- Re-export the type beside `ArtifactDownloadOutput`.

### 3. Waiting queue: `P/🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs`
- After `    pub typed_effect_outbox: ArtifactFixedQueue<OwnedHostEffect>,` add `    pub download_notices: ArtifactFixedQueue<ArtifactDownloadNotice>,`.
- After `            typed_effect_outbox: ArtifactFixedQueue::new(TYPED_OPERATION_HOST_OUTBOX_SLOTS),` add `            download_notices: ArtifactFixedQueue::new(TYPED_OPERATION_HOST_OUTBOX_SLOTS),`.
- Birth table: add the field's row beside the `EFFECT_OUTBOX_FIELD` rows (`birth_demands`, the demand match, the step match) and count it in `pub const INITIAL_FIELDS:usize=40+…`.

### 4. Publication, never failing: `…/📬️typed-operation-unit/🦀️.rs`
In the arm `ArtifactToolCompletionValue::Download(Ok(download), ephemeral) => {`, before `if (!ephemeral.presence.is_empty()`:
```rust
if !download.notices.is_empty() {
    let copy_bytes=download.notices.len()*std::mem::size_of::<ArtifactDownloadNotice>();
    if !cx.retained_work_can_enter(semio_framework_value::RetirementDemand{copy_bytes,depth:1,..Default::default()}){return Ok(())}
    for notice in download.notices.drain(..){drop(self.tools.download_notices.push(notice));}
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
}
```
`push` handing the notice back means the queue is full (32 unread): that notice is dropped. Check while editing: the dropped `String` and the drained `Vec` backing must be retired through the owned route if the funding tests count every release.

### 5. Delivery: `P/🧵️instance/🔌️plugin-app-impl/🦀️.rs`
- In `fn take_typed_operation_effect`, replace `self.tools.typed_effect_outbox.pop().map(|owned|owned.effect)` with
```rust
self.tools.typed_effect_outbox.pop().map(|owned|owned.effect)
    .or_else(||self.tools.download_notices.pop().map(|notice|Effect::Notify{message:notice.message}))
```
A notice leaves only when the effect outbox is empty, so a full outbox only delays it; a pending file picker delays it too.
- Both `|| self.tools.typed_effect_outbox.len() != 0` (the pending and the runnable check) gain `|| self.tools.download_notices.len() != 0`.

### 6. Close, silent: `P/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/`
- `🦀️.rs`: after the `if let Some(effect) = self.tools.typed_effect_outbox.pop() {…}` block add the same block for `self.tools.download_notices.pop()` (drop, `return done(handoff())`).
- `🦀️.rs`: beside every `typed_effect_outbox.len() == 0` / `!= 0` (three checks, one with the label `"typed_effect_outbox"`) add `download_notices`.
- `🧺️empty-backings/🦀️.rs`: beside `$access!($app.tools.typed_effect_outbox),` add `$access!($app.tools.download_notices),`.

### 7. Draw: the sentences
New in `S/🧬️schema/📢️fault-notices/` (beside the fault table): `drawing_output_notices() -> &'static [(&'static str, LocalizedLabel, LocalizedLabel)]` = code, one, many, with `{count}` in "many". Rows: the table under "What exports simplify".

### 8. Draw: command `E/🎮️commands/📤️export-document/🧵️export/🦀️.rs`
- `struct DownloadOwners{clipboard:Vec<u8>,` gains `notices:Vec<OutputNotice>,` (constructor `notices:Vec::new()`).
- Replace `self.download.original_mut().unwrap().raw = Some(handoff.output);` with
```rust
let mut output = handoff.output;
let owners = self.download.original_mut().unwrap();
owners.notices = std::mem::take(&mut output.notices);
owners.raw = Some(output);
```
- Make `let download = ArtifactDownloadOutput::new(…)?;` `let mut`, then:
```rust
let sentences: Vec<String> = drawing_output_notices().iter().filter_map(|(code, one, many)| {
    let notice = owners.notices.iter().find(|notice| notice.code.0 == *code)?;
    Some(said(input, if notice.count == 1 { one } else { many }).replace("{count}", &notice.count.to_string()))
}).collect();
if !sentences.is_empty() { download.notices.push(ArtifactDownloadNotice { message: sentences.join(" ") }); }
```
- `said(input, label)` is today private in `📥️import-pdf/🧵️admission/🦀️.rs` (view terminology and locale; without a view both languages, none assumed). Move it to a module both commands import; do not copy it.

### 9. Draw: writers
Each writer counts what it simplified and returns the counts in its progress; the producer (`📦️owned`) calls `owners.raw.….notice(OutputNoticeCode("…"), count, …)` when it takes the pages. For EPS the count exists (`progress.rasterised`); the other counters are new work in the PDF, SVG and EPS writers, and their owners' to add.

## Language: import still passing a `german: bool`

**PDF import has none any more:** its report now returns a `LocalizedLabel` (`pdf_import_notice`, `said`), changed by another author on 2026-12-22/23. SVG import and paste still do:

| File | Anchor | Change |
| --- | --- | --- |
| `S/🚪️io/📥️import/…/🎨️svg/🔖️1.1/✳️any/📄️document/📢️report/🦀️.rs` | `fn label(self,german:bool)->&'static str {` and `if german{de}else{en}` | return both, as the PDF `nouns` do |
| same | `pub fn svg_import_notice(dropped:&SvgDropped,german:bool)->String {` | `-> Option<LocalizedLabel>` |
| same folder `🟦️.ts` | `export function svgImportNotice(dropped:SvgDropped,locale:"en"\|"de"):string {` | return `{en,de}` or `undefined`, as `pdfImportNotice` |
| `E/🎮️commands/📥️import-svg/🧵️admission/🦀️.rs` | `let german=input.context.and_then(` and `let notice=svg_import_notice(job.dropped(),german);` | label, then `said` |
| `E/📋️clipboard/🧵️job/🎨️svg/🦀️.rs` | `pub fn merged_notice(merged:usize,german:bool)->String {` | `-> Option<LocalizedLabel>`; also needs a singular ("1 group" reads "1 groups" today) |
| `E/📋️clipboard/🧵️job/🦀️.rs` | `let german=request.ui_axes.is_some_and(` and `self.notice=[svg_import_notice(&self.dropped,german),svg::merged_notice(merged,german)]` | join the labels, resolve with `request.ui_axes`; without axes say both |
| `…/🎨️svg/…/📄️document/🧪️tests/🔬️unit/🦀️.rs` | `svg_import_notice(job.dropped(),false)` / `true` | compare labels |
| `…/🧪️tests/🔬️unit/🟦️.ts` | `svgImportNotice(dropped,"en")`, `"de"`, `svgImportNotice({},"en")` | compare labels |

## What exports simplify without telling anyone

Read in the writers; only what a person can notice. Counts are per export.

| Format | Codes that apply |
| --- | --- |
| PNG | **Nothing.** Too large a size is refused, not reduced. Pattern fills are sampled nearest, but the editor paints with the same code, so nothing differs from the screen. |
| PDF | `text-outlined`, `image-unsmoothed`, `layer-rasterised` (blurred layers and blurred shadows), `raster-reduced` |
| SVG | `text-needs-font` (text with typography stays `<text>`), `pattern-unsmoothed` (`image-rendering="optimizeSpeed"` on pattern images only) |
| EPS | `text-outlined`, `image-unsmoothed`, `eps-rasterised`, `raster-reduced` |

All codes start `drawing.export.`. "one" / "many":

| Code | English | Deutsch |
| --- | --- | --- |
| `text-outlined` | 1 text was exported as shapes and can no longer be selected or edited. / {count} texts were exported as shapes and can no longer be selected or edited. | 1 Text wurde als Form exportiert und lässt sich nicht mehr auswählen oder bearbeiten. / {count} Texte wurden als Formen exportiert und lassen sich nicht mehr auswählen oder bearbeiten. |
| `text-needs-font` | 1 text needs its font on the other computer and can look different there. / {count} texts need their fonts on the other computer and can look different there. | 1 Text braucht seine Schrift auf dem anderen Rechner und kann dort anders aussehen. / {count} Texte brauchen ihre Schriften auf dem anderen Rechner und können dort anders aussehen. |
| `image-unsmoothed` | 1 image is not smoothed and can look blocky when enlarged. / {count} images are not smoothed and can look blocky when enlarged. | 1 Bild wird nicht geglättet und kann vergrößert pixelig wirken. / {count} Bilder werden nicht geglättet und können vergrößert pixelig wirken. |
| `pattern-unsmoothed` | 1 image pattern is not smoothed and can look blocky when enlarged. / {count} image patterns are not smoothed and can look blocky when enlarged. | 1 Bildmuster wird nicht geglättet und kann vergrößert pixelig wirken. / {count} Bildmuster werden nicht geglättet und können vergrößert pixelig wirken. |
| `layer-rasterised` | 1 blurred part was exported as an image. / {count} blurred parts were exported as images. | 1 weichgezeichneter Teil wurde als Bild exportiert. / {count} weichgezeichnete Teile wurden als Bilder exportiert. |
| `eps-rasterised` | 1 part was exported as an image because EPS has no transparency. / {count} parts were exported as images because EPS has no transparency. | 1 Teil wurde als Bild exportiert, weil EPS keine Transparenz kennt. / {count} Teile wurden als Bilder exportiert, weil EPS keine Transparenz kennt. |
| `raster-reduced` | 1 image area was exported at a lower resolution because it is very large. / {count} image areas were exported at a lower resolution because they are very large. | 1 Bildbereich wurde in geringerer Auflösung exportiert, weil er sehr groß ist. / {count} Bildbereiche wurden in geringerer Auflösung exportiert, weil sie sehr groß sind. |


## Tests

New:
| Test | What it shows |
| --- | --- |
| full effect outbox (fault injection): fill `typed_effect_outbox` to its capacity, export | the download completes, no fault; after the outbox is drained the `Notify` arrives exactly once |
| full notice queue: fill `download_notices`, export | the download completes, no fault, the extra notice is gone |
| close with a waiting notice | no fault; the ledger is balanced |
| bounds | the same code twice adds counts; a ninth code is dropped |
| retirement, one per new owned type: `OutputNoticeCode`, `OutputNoticeSeverity`, `OutputNotice`, `ArtifactDownloadNotice`, `ArtifactFixedQueue<ArtifactDownloadNotice>`, `OwnedSerializerOutput` with notices, `ArtifactDownloadOutput` with notices | `physical_close` under exact grants, zero heap left |
| language-neutral fixture `code, count, locale → sentence` for 1 and 2 in EN and DE | the table of step 7 |

Existing tests touched:
| Test | Effect |
| --- | --- |
| `P/🧪️tests/…-part-4/🎞️host-events-media-cancel-and-download-seam/🦀️.rs` | download seam; the place for the two full-queue cases |
| `P/🧪️tests/…-part-3/📍️retained-operation-close-and-checkpoint/🦀️.rs` | close; the new queue must be empty |
| serializer tests | build through `empty()`, expected unchanged |
| `E/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` | export through the command; add an EPS export of a translucent layer |
| the two SVG import unit tests above | labels instead of strings |

## Construction and pattern sites in the whole tree (coordinator, 2026-12-23 00:08)

Text search for literals and patterns of `OwnedSerializerOutput` and `ArtifactDownloadOutput` and their `size_of`; repeat right before the batch.

- `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📤️serialization/📦️owned/🦀️.rs:47`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs:319`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs:147`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs:215`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️original-download-custody/🧪️tests/🎟️integration.rs:24`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️original-download-custody/🧪️tests/🎟️integration.rs:30`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️original-download-custody/🧪️tests/🦀️.rs:166`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️original-download-custody/🧪️tests/🦀️.rs:174`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs:50`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs:195`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📊️export-schedule-csv/🧵️.rs:136`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🌿️gbxml/🦀️.rs:80`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs:274`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🌍️geojson/🦀️.rs:242`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📤️export/🦀️.rs:67`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️ifc-output/🦀️.rs:136`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🦀️.rs:71`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🦀️.rs:223`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🧪️tests/🦀️.rs:113`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️ifc-output/🧪️tests/🦀️.rs:43`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🦀️.rs:113`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🦀️.rs:115`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧪️tests/🦀️.rs:392`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧪️tests/🦀️.rs:394`
