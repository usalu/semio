"""📐 Stage the funded artboard with owned snapshot custody and cancellation return."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
from sys import argv

assert argv[1:] in ([], ["--paired"])
paired = argv[1:] == ["--paired"]
name, digest = (
    ("draw-viewer-paired-image-reference-dec12.zip","5171c60e63e2c4556d035ab2fdc307caa8a4b9228d7bd6febd24c48845ff7143")
    if paired else ("draw-raster-graph-reservation-dec12.zip","323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509")
)
base = generated / name
assert sha256(base.read_bytes()).hexdigest() == digest
with ZipFile(base) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}

def once(body, anchor, replace):
    assert body.count(anchor) == 1, anchor
    return body.replace(anchor, replace)

def prepare(body):
    anchor = '  if self.suspended_snapshot.is_some()||self.cancelled||self.progress.work!=0{return Err(DocumentSceneError::literal("Drawing hydration source unavailable"))}'
    assert body.count(anchor) == 1
    return once(body,anchor,anchor+'''
  self.take_snapshot_for_projection(grant)
 }
 /// 📤 Lends the immutable snapshot to a paused projection owner.
 pub fn take_snapshot_for_projection(&mut self,grant:semio_framework_value::RetainedCloneGrant)->Result<Option<(store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,semio_framework_value::RetainedCloneProgress)>,DocumentSceneError>{
  if self.suspended_snapshot.is_some()||self.cancelled{return Err(DocumentSceneError::literal("Drawing projection source unavailable"))}''')

def mounted(body):
    start = body.index(" fn prepare_frame(")
    end = body.index(" fn transfer(",start)
    body = body[:start]+''' fn artboard_holds_read(&self)->bool{self.artboard_work.as_ref().is_some_and(ArtboardWork::has_read)}
 fn return_artboard_read(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.fuel_remaining()==0{return Ok(false)}
  let artboard=self.artboard_work.as_mut().ok_or_else(||ValueError::invariant("drawing artboard owner missing"))?;
  let producer=self.producer.as_mut().ok_or_else(||ValueError::invariant("drawing artboard vector owner missing"))?;
  let Some(progress)=artboard.return_to(producer,cx.retained_grant())?else{return Ok(false)};
  cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)
 }
 fn prepare_frame(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let grant=cx.retained_grant();
  if cx.should_yield(){return Ok(())}
  let authored=if self.artboard_work.is_none(){
   let producer=self.producer.as_mut().ok_or_else(||ValueError::invariant("drawing artboard vector owner missing"))?;
   let doc=producer.document().ok_or_else(||ValueError::invariant("drawing viewer snapshot missing"))?;
   let authored=doc.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0).map(|a|[a.width,a.height]);
   if authored.is_none(){
    let owner_bytes=std::mem::size_of::<Option<ArtboardWork>>();
    let Some(child_bytes)=grant.maximum_copy_bytes.checked_sub(owner_bytes)else{return Ok(())};
    let child=RetainedCloneGrant{maximum_copy_bytes:child_bytes,..grant};
    if child.maximum_items==0||child.maximum_depth==0||child_bytes<DocumentVectorJob::snapshot_hydration_take_bytes(){return Ok(())}
    let slot=&mut self.artboard_work;
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<Option<RetainedCloneProgress>,ValueError>{
     if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
     let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("drawing artboard Source turn missing"))?.issuer();
     let Some((read,mut progress))=producer.take_snapshot_for_projection(child).map_err(|_|ValueError::invariant("drawing artboard snapshot take refused"))?else{return Ok(None)};
     progress.copied_bytes+=owner_bytes;*slot=Some(ArtboardWork::new(read,issuer));Ok(Some(progress))
    })?else{return Ok(())};
    cx.consume_work(work);
    if let Some(progress)=result?{cx.consume_retained(progress)?}
    return Ok(())
   }
   authored
  }else{None};
  let dimensions=if let Some(value)=authored{value}else{
   let owner=self.artboard_work.as_mut().unwrap();
   if !owner.done(){
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|owner.step(effect))?else{return Ok(())};
    cx.consume_work(work);cx.consume_retained(result?)?;return Ok(())
   }
   if owner.has_read(){self.return_artboard_read(cx)?;return Ok(())}
   owner.dimensions().ok_or_else(||ValueError::invariant("drawing artboard dimensions missing"))?
  };
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<SceneFrame>>()+std::mem::size_of::<Option<ArtboardWork>>(),..Default::default()};
  if cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(())}
  cx.consume_retained(progress)?;cx.consume_fuel(1);
  self.frame=Some(SceneFrame::new(dimensions[0],dimensions[1]).with_authored(authored));
  self.artboard_work=None;Ok(())
 }
'''+body[end:]
    anchor = 'self.hydration_candidate.is_some(){if outcome==SceneTransfer::Discard'
    body = once(body,anchor,'self.hydration_candidate.is_some()||self.artboard_holds_read(){if outcome==SceneTransfer::Discard')
    anchor = 'if !state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision)){return Ok(true)}'
    body = once(body,anchor,'''let has_authority=state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision))
    ||state.artboard_work.as_ref().is_some_and(|owner|owner.authority_matches(self.identity.generation,self.identity.revision));
   if !has_authority{return Ok(true)}''')
    anchor = '   if state.deferred_transfer.is_some(){let p=RetainedCloneProgress'
    body = once(body,anchor,'    if state.artboard_holds_read(){state.return_artboard_read(cx)?;return Ok(false)}\n'+anchor)
    anchor = '   if state.hydration_read.is_some(){return Ok(RetirementDemand{copy_bytes:DocumentVectorJob::snapshot_hydration_return_bytes(),depth:1,..Default::default()})}'
    body = once(body,anchor,anchor+'\n    if state.artboard_holds_read(){return Ok(RetirementDemand{copy_bytes:ArtboardWork::return_bytes(),depth:1,..Default::default()})}')
    start = body.index(" fn close_step(")
    returned = body.rfind("\n", start, body.index("}else if let Some(child)=&mut self.returned{", start))+1
    private = body.rfind("\n", returned, body.index("}else if let Some(child)=&mut self.paint_cleanup{", returned))+1
    prior = body[returned:private]
    assert "}else if let Some(read)=self.cleanup.as_mut().and_then(DocumentVectorRetirement::release_snapshot_read){" in prior
    body = body[:returned]+body[private:]
    first = body.rfind("\n", start, body.index("if let Some(child)=&mut self.lane_retire{", start))+1
    lane = body[first:body.index("\n",first)]
    body = body[:first]+prior.replace("}else if","if",1)+lane.replace("if let Some(child)", "}else if let Some(child)",1)+body[first+len(lane):]

    start = body.index(" fn demands(")
    index = body.index("child!(&self.returned);",start)
    returned = body.rfind("\n",start,index)+1
    end = body.index("\n",body.index("DocumentVectorRetirement::source_pending",index))+1
    earlier = body[returned:end]
    body = body[:returned]+body[end:]
    first = body.rfind("\n",start,body.index("child!(&self.lane_retire);",start))+1
    body = body[:first]+earlier+body[first:]
    anchor = "}else if let Some(read)=self.cleanup.as_mut().and_then(DocumentVectorRetirement::release_snapshot_read){\n    plugin_pay_unit(effect)?;\n    self.returned=Some(ControlledRetirement::retain(read));"
    replacement = """}else if self.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending){
    if effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}
    plugin_pay_unit(effect)?;
    let read=self.cleanup.as_mut().and_then(DocumentVectorRetirement::release_snapshot_read).ok_or_else(||ValueError::invariant("drawing cleanup snapshot read missing"))?;
    self.returned=Some(ControlledRetirement::retain(read));"""
    pattern = r"\n[ \t]*".join(re.escape(line.lstrip()) for line in anchor.splitlines())
    result, count = re.subn(pattern, lambda _:replacement, body)
    assert count == 1
    return result

updated = {}
for suffix, change in (
    ("/📋️prepare/🦀️.rs", prepare), ("/🧵️mounted/🦀️.rs", mounted),
    ("/📐artboard-work/🦀️.rs", lambda _: (ticket/"artboard-owned-work-dec12.rs").read_text()),
):
    name, = (name for name in entries if name.endswith(suffix))
    entries[name] = change(entries[name].decode()).encode()
    updated[name] = sha256(entries[name]).hexdigest()
stage = loads(entries["stage.json"])
stage["id"] = "draw-artboard-paired-work-dec12" if paired else "draw-artboard-owned-work-dec12"
stage["title"] = "Retain the Original Snapshot Through Funded Artboard Traversal"
assert all(name.removeprefix("tree/") in stage["bases"] for name in updated)
entries["stage.json"] = dumps(stage, ensure_ascii=False).encode()
output = generated / (stage["id"] + ".zip")
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
print(dumps({"archive": sha256(output.read_bytes()).hexdigest(), "bodies": updated}, ensure_ascii=False))
