from pathlib import Path
import difflib,re,sys
ticket=Path(__file__).parent.resolve()
draw=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any")
builder=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(builder[builder.index("def changed_files(patch):"):builder.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"typed-raster-scene-dec10.DRAFT.patch").read_text())
scope["changed_files"]((ticket/"export-authenticated-raster-caller.DRAFT.patch").read_text())
changed={}
p=draw/"🚪️io/📤️export/📦️owned/🦀️.rs"
text=scope["staged"][p.resolve()]
old=" pub fn advance(&mut self,generation:u64,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,Fault>{self.advance_with_rasters(None,generation,revision,cx)}"
new=""" /// 🖼️ Advances export with a short borrow of a current mounted raster cache when present.
 pub fn advance(&mut self, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, Fault> {
  let Some(issuer) = self.raster_lookup_issuer() else {
   return self.advance_with_rasters(None, generation, revision, cx);
  };
  semio_s_artifact_draw_drawing_scene_mounted::with_snapshot_raster_lookup(issuer, generation, revision, |rasters| {
   self.advance_with_rasters(rasters, generation, revision, cx)
  })
 }

 fn raster_lookup_issuer(&self) -> Option<usize> {
  self.read.as_ref().and_then(|read| read.lease_identity().map(|(issuer, _, _)| issuer))
   .or_else(|| self.vector.as_ref().and_then(DocumentVectorJob::snapshot_lease_issuer))
   .or_else(|| self.raster.as_ref().and_then(DocumentRasterJob::snapshot_lease_issuer))
 }"""
assert text.count(old)==1
edited=text.replace(old,new)
old="   let issuer=self.read.as_ref().and_then(|read|read.lease_identity().map(|(issuer,_,_)|issuer)).or_else(||self.vector.as_ref().and_then(DocumentVectorJob::snapshot_lease_issuer)).or_else(||self.raster.as_ref().and_then(DocumentRasterJob::snapshot_lease_issuer));"
assert edited.count(old)==1
changed[p]=(text,edited.replace(old,"   let issuer = self.raster_lookup_issuer();"))
p=draw/"🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml"
text=p.read_text()
old="semio-s-artifact-draw-drawing-scene = { workspace = true }\n"
assert text.count(old)==1
mounted=draw/"🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust"
relative=__import__("os").path.relpath(mounted,p.parent)
changed[p]=(text,text.replace(old,old+f'semio-s-artifact-draw-drawing-scene-mounted = {{ path = "{relative}" }}\n'))
out=ticket/"draw-export-mounted-raster.DRAFT.patch"
out.write_text("".join("".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}")) for path,(old,new) in changed.items()))
print(out)
