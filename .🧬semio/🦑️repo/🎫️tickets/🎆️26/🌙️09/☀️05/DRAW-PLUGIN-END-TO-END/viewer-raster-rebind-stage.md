# Staged raster URI rebind prerequisite

This is a proposed targeted patch, not applied to the live guest. It permits a completed URI owner to move with a shape-only scene patch only after the actual source and destination assets prove the same retained raster allocation. It does not schedule encoding or project the result to Canvas2d. The caller must execute it only at the existing successful `patch` transfer and keep both assets borrowed throughout the call; a changed raster requires new work. Capturing the address is safe only while one of those assets or the worker owns the allocation; the integer alone is not an ownership lease. The check is therefore deliberately inseparable from the two borrowed assets.

Target `🧬️schema/🎬️scene/🖼️asset/🦀️.rs`:

```diff
-pub struct PreparedRasterUri{identity:SceneIdentity,index:usize,uri:PngDataUri}
+pub struct PreparedRasterUri{identity:SceneIdentity,index:usize,address:usize,uri:PngDataUri}
 impl PreparedRasterUri{
  pub fn bytes(&self,identity:SceneIdentity,index:usize)->Option<&[u8]>{(self.identity.matches(identity)&&self.index==index).then(||self.uri.bytes())}
+ pub fn rebind(&mut self,old:SceneIdentity,old_index:usize,old_asset:&RasterSceneAsset,next:SceneIdentity,next_index:usize,next_asset:&RasterSceneAsset,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
+  let bytes=std::mem::size_of::<SceneIdentity>()+std::mem::size_of::<usize>();
+  if !self.identity.matches(old)||self.index!=old_index||old.instance!=next.instance||old.base!=next.base||old_asset.id!=next_asset.id||!std::sync::Arc::ptr_eq(&old_asset.image,&next_asset.image)||std::ptr::from_ref(old_asset.image.as_ref()) as usize!=self.address{return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-rebind-mismatch")),work:0}}
+  if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}
+  self.identity=next;self.index=next_index;
+  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}
+ }
 }
-pub struct PreparedRasterSourceWork{identity:SceneIdentity,index:usize,worker:Option<RasterUriWork>,rejected:Option<ControlledRetirement<RasterLease>>,failure:Option<ValueError>,closing:bool}
+pub struct PreparedRasterSourceWork{identity:SceneIdentity,index:usize,address:usize,worker:Option<RasterUriWork>,rejected:Option<ControlledRetirement<RasterLease>>,failure:Option<ValueError>,closing:bool}
```

The returned progress must be charged to the same caller before publication; the caller must reserve the quote before invoking this mutation. The constructor and output transfer also need the exact following substitutions, while preserving all unrelated live edits:

```diff
-Self{identity,index,worker,rejected,failure,closing:false}
+Self{identity,index,address:std::ptr::from_ref(asset.image.as_ref()) as usize,worker,rejected,failure,closing:false}
-PreparedRasterUri{identity:self.identity,index:self.index,uri}
+PreparedRasterUri{identity:self.identity,index:self.index,address:self.address,uri}
```

The native fixture must construct a completed URI using the existing `exact_candidate_keeps_the_captured_raster_and_gates_publication` funding helpers; attempt rebind with zero items and one-byte-short copy and assert zero work, zero receipt and old bytes still available; attempt same-ID replacement and cross-instance/base and assert refusal with unchanged output; then rebind to a different generation/revision using the exact same `Arc<RasterImage>`, charge the returned receipt through `receive_original_retained_work`, assert old identity no longer reads and new identity reads the byte-identical PNG, and retire both URI and asset with the fixture's `retire`. Cancellation during the preceding worker keeps output private and uses its existing controlled close.

The rest of the first end-to-end change must not be inferred from this local rebind. A separate bounded asset job must register through `initialize`/the mounted pending-effects seam and run **after** the vector picture is published, so a large PNG cannot delay initial vector canvas display. It must retain the exact displayed shell and build, authorize each step, reject stale completion, publish only a complete URI, trigger a canvas invalidation with payload generation, and retire the URI table along with that visual. A shape-only `patch` can transfer the table only after proving all entry rebinds and funding the atomic movement; otherwise invalidate and re-encode. Viewer projection must not synchronously clone an unbounded data URI into cached JSON. The existing surface serializes `layers_json` as a whole string and currently offers no bounded retained source-to-surface handoff; implementing that bridge and its cancellation is required before claiming a mounted viewer fix.

## Exact native owner test to append after the existing tests

This test uses the real candidate, funding caller and controlled-retirement helpers already in the scene asset unit module. It is staged and has not been compiled against the production crate.

```rust
#[test]
fn same_raster_uri_rebind_is_funded_and_rejects_replacement() {
 let (old,index,asset,replacement)=fixture();
 let same=RasterSceneAsset{id:asset.id.clone(),image:Arc::clone(&asset.image)};
 let next=SceneIdentity{generation:old.generation+1,revision:[18;32],..old};
 let mut caller=caller();let mut candidate=None;
 caller.turn(grant(),|cx|{
  let turn=PreparedRasterSourceWork::admit(old,index,&asset,67_108_864,100_000_000,cx.retained_grant());
  let result=turn.result.map(|value|{let(job,progress)=value.unwrap();candidate=Some(job);RetainedCloneStep::Progress(progress)});
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 let mut candidate=candidate.unwrap();
 for _ in 0..10000 {
  if candidate.output_ready(){break}
  caller.turn(grant(),|cx|{semio_framework_job::receive_original_retained_work(cx,candidate.advance(4096,cx.retained_grant()))?;Ok(())}).unwrap();
 }
 assert!(candidate.output_ready());let mut output=None;
 caller.turn(grant(),|cx|{
  let turn=candidate.take_output(old,index,cx.retained_grant());
  let result=turn.result.map(|value|{let(uri,progress)=value.unwrap();output=Some(uri);RetainedCloneStep::Progress(progress)});
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 let mut output=output.unwrap();
 let bytes=std::mem::size_of::<SceneIdentity>()+std::mem::size_of::<usize>();
 for denied in [RetainedCloneGrant{maximum_items:0,..grant()},RetainedCloneGrant{maximum_copy_bytes:bytes-1,..grant()}] {
  let turn=output.rebind(old,index,&asset,next,index,&same,denied);
  assert_eq!(turn.work,0);assert!(turn.result.unwrap().is_none());
  assert!(output.bytes(old,index).is_some());
 }
 assert!(output.rebind(old,index,&asset,next,index,&replacement,grant()).result.is_err());
 assert!(output.bytes(old,index).is_some());
 caller.turn(grant(),|cx|{
  let turn=output.rebind(old,index,&asset,next,index,&same,cx.retained_grant());
  let result=turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap()));
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 assert!(output.bytes(old,index).is_none());
 assert!(output.bytes(next,index).unwrap().starts_with(b"data:image/png;base64,"));
 close(&mut candidate,&mut caller);retire(&mut caller,output);
 retire(&mut caller,same);retire(&mut caller,asset);retire(&mut caller,replacement);
 caller.retire(grant());
}
```

The independent lightweight executable `viewer-raster-rebind-check.rs` passed one native unit test under direct pinned Rustc. It checks the same identity, pointer, denial and accounting predicate with local stand-in types; it does not compile or exercise the production owner or satisfy the mounted integration gate.
