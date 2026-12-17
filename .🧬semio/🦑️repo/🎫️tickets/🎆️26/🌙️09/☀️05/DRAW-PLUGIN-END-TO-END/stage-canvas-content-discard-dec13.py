from pathlib import Path
import zipfile,hashlib,difflib
root=Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END";out=ticket/"🗑️generated/canvas-content-discard";out.mkdir(parents=True,exist_ok=True)
archive=ticket/"🗑️generated/wgpu-mounted-canvas-raster-jpeg-metadata-dec13.zip"
with zipfile.ZipFile(archive) as z:
 name=next(n for n in z.namelist() if "🪣️packet-image-and-blend/🦀️.rs" in n)
 old=z.read(name).decode()
s=old
def replace(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
replace('/// 🚥 Advances one private conversion boundary.','''/// 🚦 Distinguishes safely identified source rejection from infrastructure failures.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasRasterFailureKind { Content, Infrastructure }

/// 🚥 Advances one private conversion boundary.''')
replace("    fault: Option<&'static str>,\n    cleaning: bool,", "    fault: Option<&'static str>,\n    failure_kind: Option<CanvasRasterFailureKind>,\n    cleaning: bool,")
replace('        let fault = if decoder.is_none() { Some("raster decoder admission refused") } else { None };','''        let fault = if decoder.is_none() { Some("raster decoder admission refused") } else { None };
        let failure_kind = if decoder.is_some() { None } else if request.source.starts_with("data:image/jpeg;") { Some(CanvasRasterFailureKind::Infrastructure) } else { Some(CanvasRasterFailureKind::Content) };''')
replace('identity: None, fault, cleaning: false,', 'identity: None, fault, failure_kind, cleaning: false,')
replace("    fault: Option<&'static str>,\n    closing: bool,", "    fault: Option<&'static str>,\n    discarding_content: bool,\n    closing: bool,")
replace('producer: None, fault: None, closing: false,', 'producer: None, fault: None, discarding_content: false, closing: false,')
replace('    pub fn begin_close(&mut self) { self.closing = true; }','''    /// 🚦 Returns only a positively identified content failure; ambiguous failures stay infrastructure.
    pub fn failure_kind(&self) -> Option<CanvasRasterFailureKind> {
        if self.unreconciled { return Some(CanvasRasterFailureKind::Infrastructure) }
        self.fault.map(|_| self.conversion.as_ref().and_then(|owner| owner.failure_kind).unwrap_or(CanvasRasterFailureKind::Infrastructure))
    }

    /// 🔑 Borrows the active original request key before its paid local cleanup begins.
    pub fn failed_content_key(&self) -> Option<&str> {
        if self.failure_kind() != Some(CanvasRasterFailureKind::Content) || self.discarding_content { return None }
        Some(self.conversion.as_ref()?.request.original()?.key.as_str())
    }

    /// 🛑 Arms cleanup of only the failed conversion after the caller has consumed its key.
    pub fn begin_discard_content(&mut self) -> bool {
        if self.discarding_content { return !self.closing }
        if self.closing || self.failed_content_key().is_none() { return false }
        self.discarding_content = true; true
    }

    /// 🔎 Reports whether a local content discard is in progress.
    pub fn discarding_content(&self) -> bool { self.discarding_content }

    /// 🧹 Retires the failed conversion while retaining the rest of the original request collector.
    pub fn discard_content_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> FrameCanvasRasterStep {
        if self.closing || !self.discarding_content { return FrameCanvasRasterStep::Fault("canvas content discard is not active", Default::default()) }
        if self.unreconciled { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }
        let step = self.close_conversion_step(effect);
        if self.conversion.is_none() && !self.unreconciled {
            self.discarding_content = false; self.fault = None;
            return step;
        }
        step
    }

    pub fn begin_close(&mut self) { self.closing = true; }''')
replace('        if self.unreconciled { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }\n        if self.closing { return self.close_step(effect) }', '        if self.unreconciled { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }\n        if self.closing { return self.close_step(effect) }\n        if self.discarding_content { return FrameCanvasRasterStep::Pending(Default::default()) }')
replace('if self.closing { return self.next_close_demand(body).map(Some) }','if self.closing || self.discarding_content { return self.next_close_demand(body).map(Some) }')
replace('if self.closing && !self.conversion_closing { return Ok(1) }','if (self.closing || self.discarding_content) && !self.conversion_closing { return Ok(1) }')
start=s.index('        if let Some(owner) = self.conversion.as_mut() {',s.index('    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect'))
end=s.index('        if self.pending_request.is_some() {',start)
block=s[start:end]
s=s[:start]+'        if self.conversion.is_some() { return self.close_conversion_step(effect) }\n'+s[end:]
anchor='    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect'
idx=s.index(anchor)
helper='''    fn close_conversion_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> FrameCanvasRasterStep {
'''+block+'''        FrameCanvasRasterStep::Complete
    }

'''
s=s[:idx]+helper+s[idx:]
(ticket/"canvas-content-discard-dec13.guarded.patch").write_text("".join(difflib.unified_diff(old.splitlines(True),s.splitlines(True),fromfile=name.removeprefix("tree/"),tofile=name.removeprefix("tree/"))))
(out/"packet.rs").write_text(s)
print("packet",name,"base",hashlib.sha256(old.encode()).hexdigest(),"result",hashlib.sha256(s.encode()).hexdigest())
