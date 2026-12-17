#!/usr/bin/env python3
"""🧵 Builds a guarded geometry-owner raster hydration candidate from captured bytes."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

generated = Path(__file__).parent / "🗑️generated"
with ZipFile(generated / "draw-raster-peer-owners-dec12.zip") as source:
    local = source.read("live/1").decode()
    peer = source.read("peer/6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106").decode()
    manifest = loads(source.read("manifest.json"))
assert sha256(peer.encode()).hexdigest() == "6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"
assert sha256(local.encode()).hexdigest() == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
path = next(p for p in manifest["live"] if p.endswith("/🧵️mounted/🦀️.rs"))
body = peer
def change(old, new):
    global body
    assert body.count(old) == 1, old[:100]
    body = body.replace(old, new, 1)
def local_part(start, end):
    assert local.count(start) == 1 and local.count(end) == 1
    return local[local.index(start):local.index(end)]

change("extern crate semio_os_kernel as store;", "extern crate semio_os_kernel as store;\n" + 'extern crate semio_os_kernel as protocol;\n#[path = "📥️raster-session.rs"]\nmod snapshot_raster_session;\n#[path = "🗃️raster-cache/🦀️.rs"]\npub mod authenticated_raster_cache;\n#[path = "🏗️raster-rebuild/🦀️.rs"]\nmod rebuild;\n#[path = "🔖️raster-reference/🦀️.rs"]\nmod reference;\nuse crate::authenticated_raster_cache::AuthenticatedRasterCache;')
change("struct State{\n", "struct State{\n activation:Option<semio_plugin::ActivationLease>,hydration:Option<snapshot_raster_session::SnapshotRasterSession>,hydration_read:Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>,hydration_candidate:Option<AuthenticatedRasterCache>,hydration_done:bool,scope_scan:usize,deferred_transfer:Option<bool>,\n raster_cache:Option<ControlledRetirement<AuthenticatedRasterCache>>,retire_raster_cache:bool,\n")
change("read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->Self{Self{identity,job_id,producer:", "read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,activation:Option<semio_plugin::ActivationLease>)->Self{Self{activation,hydration:None,hydration_read:None,hydration_candidate:None,hydration_done:false,scope_scan:0,deferred_transfer:None,raster_cache:None,retire_raster_cache:false,identity,job_id,producer:")
accept = local_part(" /// 🔐️ Retains only a published raster cache", " fn prepare_frame(")
change(" fn transfer(&mut self,adopt:bool){", accept + " fn transfer(&mut self,adopt:bool){if self.hydration.is_some()||self.hydration_read.is_some()||self.hydration_candidate.is_some(){self.deferred_transfer=Some(adopt&&!self.cancelled);return}self.retire_raster_cache=!adopt;")
change("fn cleanup_pending(&self)->bool{", "fn cleanup_pending(&self)->bool{self.deferred_transfer.is_some()||self.cancelled&&self.activation.is_some()||self.retire_raster_cache&&self.raster_cache.is_some()||")
change("  if let Some(child)=&mut self.returned{", "  if self.retire_raster_cache&&self.raster_cache.is_some(){let child=self.raster_cache.as_mut().unwrap();if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}plugin_pay_unit(effect)?;self.raster_cache=None;\n  }else if let Some(child)=&mut self.returned{")
change("  }else{\n   return Ok(RetainedCloneStep::Complete(Default::default()));", "  }else if self.cancelled&&self.activation.is_some()&&self.hydration.is_none(){plugin_pay_unit(effect)?;self.activation=None;\n  }else{\n   return Ok(RetainedCloneStep::Complete(Default::default()));")
change("  child!(&self.returned);", "  if self.retire_raster_cache{child!(&self.raster_cache);}\n  child!(&self.returned);")
change("  Ok([0;4])\n }\n fn begin_close", "  if self.cancelled&&self.activation.is_some(){return Ok([0,0,0,1])}\n  Ok([0;4])\n }\n fn begin_close")
change("fn empty(&self)->bool{", "fn empty(&self)->bool{self.hydration.is_none()&&self.hydration_read.is_none()&&self.hydration_candidate.is_none()&&self.deferred_transfer.is_none()&&self.activation.is_none()&&self.raster_cache.is_none()&&")
change("struct GeometryJob{", local_part("/// 🔐️ Delivers only a verified exact-revision cache", "struct GeometryJob{") + "struct GeometryJob{")
change("    match producer.advance_original(cx){", "    let lookup=state.raster_cache.as_ref().and_then(ControlledRetirement::original);\n    match match lookup{Some(cache)=>producer.advance_original_with_rasters(cache,cache.revision(),cx),None=>producer.advance_original(cx)}{")
change("impl BoundedJob for GeometryJob{", local_part("fn snapshot_scope_busy(", "impl BoundedJob for GeometryJob{") + "impl BoundedJob for GeometryJob{")
change("{Ok(self.advance(cx))}", "{if !self.hydrate(cx)?{return Ok(JobStep::Running(None))}Ok(self.advance(cx))}")
close = local_part("  {let mut shell=match self.shell.try_borrow_mut()", "  let grant=cx.retained_grant();let demand=self.retirement_demands(0)?;")
close = close.replace("Option<SceneTransfer>", "Option<bool>").replace("state.transfer(SceneTransfer::Discard)", "state.transfer(false)")
change(" fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{\n  let grant", " fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{\n" + close + "  let grant")
demands = local_part(" fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{", " fn cancel(&mut self)")
demands = demands.replace("Option<SceneTransfer>", "Option<bool>")
change(local_part(" fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{", " fn cancel(&mut self)") if False else " fn retirement_demands(&self,_copy:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{release_bytes:self.input.as_ref().map_or_else(||self.restored.as_ref().map_or(0,Vec::capacity),Vec::capacity),depth:1,..Default::default()})}\n", demands)
change("FnOnce()->Result<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,Fault>", "FnOnce()->Result<(store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,Option<semio_plugin::ActivationLease>),Fault>")
change("let Ok(read)=take()", "let Ok((read,activation))=take()")
change("State::new(i.identity,job,read)", "State::new(i.identity,job,read,activation)")
body += "\n" + local_part('#[path = "🖼️visible-raster-roots.rs"]', "/// 🪪️ Borrows a published raster lookup") + local[local.index("/// 🪪️ Borrows a published raster lookup"):]
stage = {"version":1,"id":"draw-mounted-raster-coordinator-dec12","lane":"agent","title":"Integrate Mounted Raster Hydration","bases":{path:sha256(peer.encode()).hexdigest()},"deletes":[]}
with ZipFile(generated / "draw-mounted-raster-coordinator-dec12.zip", "w", ZIP_DEFLATED) as out:
    out.writestr("stage.json", dumps(stage, ensure_ascii=False))
    out.writestr("tree/" + path, body)
print(dumps({"base":stage["bases"][path],"candidate":sha256(body.encode()).hexdigest(),"bytes":len(body.encode())}))
