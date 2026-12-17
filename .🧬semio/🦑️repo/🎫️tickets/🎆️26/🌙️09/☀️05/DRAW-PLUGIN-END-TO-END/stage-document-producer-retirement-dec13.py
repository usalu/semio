"""🧷 Stage source-matched retained-document producer retirement."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

p=Path(__file__).parent
g=p/"🗑️generated"
source=g/"wgpu-twelve-stage-composed-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e"
with ZipFile(source) as z:
 m=json.loads(z.read("stage.json"))
 suffixes=("retained-document-consumer/🦀️.rs","🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs","🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs","🧊️renderer/🧾️frame-build/🦀️.rs")
 paths=[next(k for k in m["bases"] if k.endswith(s)) for s in suffixes]
 old={k:z.read("tree/"+k) for k in paths}
def replace(s,a,b,n=1):
 assert s.count(a)==n,(a,s.count(a),n)
 return s.replace(a,b)
doc,child,panel,frame=(old[k].decode() for k in paths)
marker="#[derive(Default)]\npub struct UiDocumentFrameCursor {"
trait="""/// 🧹 Retires one source-facing document producer under its original job turn.
pub trait UiDocumentProducerRetirement: Send {
    fn terminal_is_empty(&self) -> bool;
    fn close_original_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure>;
}

"""
doc=replace(doc,marker,trait+marker)
doc=replace(doc,"pub struct UiDocumentFrameCursor {\n    phase:", "pub struct UiDocumentFrameCursor {\n    producer: Option<Box<dyn UiDocumentProducerRetirement>>,\n    phase:")
marker="impl UiDocumentFrameCursor {\n"
methods="""    /// 🧹 Whether no pre-install producer remains in this cursor.
    pub fn retirement_is_empty(&self) -> bool { self.producer.is_none() }

    /// ♻️ Returns one bounded close step without dropping an unpaid producer.
    pub fn close_original_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, RetainedCloneProgress};
        let Some(producer) = self.producer.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }); };
        if !producer.terminal_is_empty() {
            let step = producer.close_original_step(cx)?;
            return match step {
                InteractiveJobCloseStep::Complete { progress } if producer.terminal_is_empty() => Ok(InteractiveJobCloseStep::Pending { progress }),
                InteractiveJobCloseStep::Complete { .. } => Err(OriginalTurnFailure::debit_original(semio_framework_value::ValueError::invariant("document producer completed before retirement"), cx)),
                other => Ok(other),
            };
        }
        let bytes = std::mem::size_of_val(producer.as_ref());
        if !cx.charge_retirement_retained_item(0, 0, bytes).map_err(|error| OriginalTurnFailure::debit_original(error, cx))? {
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
        }
        self.producer = None;
        Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() } })
    }

    /// 🔄 Retires the producer before resetting this document cursor.
    pub fn reset_original_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.retirement_is_empty() { *self = Self::default(); return Ok(true); }
        let _ = self.close_original_step(cx)?;
        Ok(false)
    }

"""
doc=replace(doc,marker,marker+methods)
child=replace(child,"    pub document: UiDocumentFrameCursor,\n","    pub document: UiDocumentFrameCursor,\n    pub document_reset_pending: bool,\n")
panel=replace(panel,"    pub child: ShellChromeChildCursor,\n","    pub child: ShellChromeChildCursor,\n    pub pending_advance: Option<ShellChromeFramePhase>,\n    pub pending_child_reset: bool,\n")
panel=replace(panel,"child: ShellChromeChildCursor::default(), parked_opportunities:","child: ShellChromeChildCursor::default(), pending_advance: None, pending_child_reset: false, parked_opportunities:")
panel=replace(panel,"matches!(self.phase, ShellChromeFramePhase::Complete)","matches!(self.phase, ShellChromeFramePhase::Complete) && self.child.document.retirement_is_empty() && self.pending_advance.is_none() && !self.pending_child_reset")
panel=replace(panel,"""        self.phase = phase;
        self.child = ShellChromeChildCursor::default();""","""        if !self.child.document.retirement_is_empty() {
            self.pending_advance = Some(phase);
            return;
        }
        self.phase = phase;
        self.child = ShellChromeChildCursor::default();""")
panel=replace(panel,"""    ) -> Result<bool,semio_framework_job::OriginalTurnFailure>{
        self.opening.advance_icon_export(cx)?;""","""    ) -> Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self::Option::is_some(&cursor.pending_advance) || cursor.pending_child_reset {
            if !cursor.child.document.reset_original_step(cx)? { return Ok(false); }
            cursor.child = ShellChromeChildCursor::default();
            cursor.pending_child_reset = false;
            if let Some(phase) = cursor.pending_advance.take() { cursor.phase = phase; }
            return Ok(false);
        }
        self.opening.advance_icon_export(cx)?;""")
panel=panel.replace("self::Option::is_some(&cursor.pending_advance)","cursor.pending_advance.is_some()")
panel=replace(panel,"""                cursor.setup += 1;
                cursor.child = ShellChromeChildCursor::default();""","""                cursor.setup += 1;
                if cursor.child.document.retirement_is_empty() {
                    cursor.child = ShellChromeChildCursor::default();
                } else {
                    cursor.pending_child_reset = true;
                }""")
panel=replace(panel,"""    ) -> bool {
        match cursor.phase {
            0 => {
                if semio_ui_theme::shell_floor_paints""","""    ) -> bool {
        if cursor.document_reset_pending {
            match cursor.document.reset_original_step(cx) {
                Ok(true) => cursor.document_reset_pending = false,
                Ok(false) => return false,
                Err(_) => { cursor.fault = true; return false; }
            }
            return false;
        }
        match cursor.phase {
            0 => {
                if semio_ui_theme::shell_floor_paints""")
old_reset="cursor.document = UiDocumentFrameCursor::default();"
new_reset="if cursor.document.retirement_is_empty() { cursor.document = UiDocumentFrameCursor::default(); } else { cursor.document_reset_pending = true; }"
panel=replace(panel,old_reset,new_reset,6)
frame=replace(frame,"""        let grant=cx.retained_grant();
        if !self.chrome.frame_effects.is_empty() {""","""        let grant=cx.retained_grant();
        if !self.chrome.child.document.retirement_is_empty() {
            let step = self.chrome.child.document.close_original_step(cx);
            return frame_received_child(step, grant, self.chrome.child.document.retirement_is_empty());
        }
        if !self.chrome.frame_effects.is_empty() {""")
frame=replace(frame,"""        self.chrome.frame_effects.is_empty() && self.previous_draw.is_none()""","""        self.chrome.child.document.retirement_is_empty() && self.chrome.frame_effects.is_empty() && self.previous_draw.is_none()""")
new=[doc,child,panel,frame]
manifest={"version":1,"id":"wgpu-document-producer-retirement-dec13","lane":"agent","title":"Retire Document Producers Before Cursor Reset","bases":{k:m["bases"][k] for k in paths},"dependencies":{k:{"stage":source.stem,"sha256":sha256(old[k]).hexdigest()} for k in paths}}
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),**{"tree/"+k:v.encode() for k,v in zip(paths,new)}}
out=g/"wgpu-document-producer-retirement-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 for k,v in sorted(entries.items()):z.writestr(ZipInfo(k),v,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(paths)}))
