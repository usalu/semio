"""📐 Compose the metered artboard owner with the captured mounted reservation stage."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
base = generated / "draw-raster-graph-reservation-dec12.zip"
assert sha256(base.read_bytes()).hexdigest() == "323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509"
with ZipFile(base) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}

def replace_member(suffix, change):
    name, = (name for name in entries if name.endswith(suffix))
    entries[name] = change(entries[name].decode()).encode()
    return name

def prepare(body):
    anchor = " pub fn document(&self)->Option<&DrawingSnapshot>{self.source.as_ref().map(DocumentVectorSource::document)}"
    assert body.count(anchor) == 1
    return body.replace(anchor, anchor + """
 /// 🔒 Borrows the original read held for this vector job.
 pub fn snapshot_read(&self)->Option<&store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{
  match self.source.as_ref(){Some(DocumentVectorSource::SnapshotRead(read))=>Some(read),_=>None}
 }""")

def mounted(body):
    start = body.index("    let document=",body.index("fn prepare_frame("))
    end = body.index("     Some(work.dimensions()",start)
    assert "cx.fuel_remaining()<64" in body[start:end]
    return body[:start]+"""     let read=self.producer.as_ref().and_then(DocumentVectorJob::snapshot_read).ok_or_else(||ValueError::invariant("drawing.viewer.snapshot-missing"))?;
     let authored=read.get().artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0).map(|a|[a.width,a.height]);let dimensions=if authored.is_some(){authored}else{
      let grant=cx.retained_grant();
      if self.artboard_work.is_none(){
       let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<ArtboardWork>>(),..Default::default()};
       if cx.should_yield()||!progress.fits(grant)||grant.maximum_depth==0{return Ok(())}
       let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|ArtboardWork::new(read,effect))?else{return Ok(())};
       cx.consume_work(work);
       if let Some(owner)=result?{cx.consume_retained(progress)?;self.artboard_work=Some(owner);}
       return Ok(())
      }
      let work=self.artboard_work.as_mut().unwrap();
      if !work.done(){
       if cx.should_yield(){return Ok(())}
       let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|work.step(read,effect))?else{return Ok(())};
       cx.consume_work(work);cx.consume_retained(result?)?;return Ok(())
      }
"""+body[end:]

updated = [replace_member("/📋️prepare/🦀️.rs", prepare), replace_member("/🧵️mounted/🦀️.rs", mounted),
           replace_member("/📐artboard-work/🦀️.rs", lambda _: (ticket/"artboard-metered-work-dec12.rs").read_text())]
stage = loads(entries["stage.json"])
stage["id"] = "draw-artboard-metered-work-dec12"
stage["title"] = "Meter Implicit Artboard Traversal"
assert all(name.removeprefix("tree/") in stage["bases"] for name in updated)
entries["stage.json"] = dumps(stage, ensure_ascii=False).encode()
output = generated / "draw-artboard-metered-work-dec12.zip"
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(name, entries[name])
print(dumps({"archive": sha256(output.read_bytes()).hexdigest(), "bodies": {name:sha256(entries[name]).hexdigest() for name in updated}}, ensure_ascii=False))
