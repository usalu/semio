from pathlib import Path
import runpy, subprocess, os
root=Path.cwd(); ticket=Path(__file__).parent
runpy.run_path(str(ticket/'glb-schema-harness.py'))
out=ticket/'🗑️generated'; f=out/'glb-schema-harness.rs'; source=f.read_text()
source=source.replace('pub struct RendererAssetPageCursor;', 'pub struct RendererAssetPageCursor { offset:usize }')
source=source.replace('fn new() -> Self { Self }', 'fn new() -> Self { Self { offset:0 } }')
source=source.replace("fn read_byte(&mut self, _: &mut RendererAssetFetchOwner) -> Result<Option<u8>, &'static str> { Ok(None) }", "fn read_byte(&mut self, owner: &mut RendererAssetFetchOwner) -> Result<Option<u8>, &'static str> { let value=owner.bytes.get(self.offset).copied(); self.offset+=usize::from(value.is_some()); Ok(value) }")
source=source.replace('pub struct RendererAssetFetchOwner;', 'pub struct RendererAssetFetchOwner { bytes:Vec<u8> }')
source=source.replace('fn received_bytes(&self) -> usize { 0 }', 'fn received_bytes(&self) -> usize { self.bytes.len() }')
assert source.endswith('    }\n}\n')
test=r'''
#[test]
fn actual_glbs_parse_and_plan() {
  for name in ["reflected", "brep"] {
    let path=std::env::var("GLB_FIXTURE_DIR").unwrap()+"/"+name+".glb";
    let bytes=std::fs::read(path).unwrap(); let mut owner=RendererAssetFetchOwner{bytes:bytes.clone()}; let mut schema=GlbSchemaCursor::new(); let mut done=false;
    for _ in 0..100_000 { if schema.step(&mut owner).unwrap() { done=true; break; } } assert!(done);
    let mut plan=GlbInstancePlanCursor::new(&schema.output); let mut done=false; for _ in 0..100_000 { if plan.step(&schema.output).unwrap() { done=true; break; } } assert!(done);
    assert!(plan.instance_len>0);
    if name=="reflected" { assert!(plan.instances.iter().flatten().all(|instance|instance.reflected)); }
    else { let view=schema.output.views[usize::from(schema.output.brep_view.unwrap())].as_ref().unwrap(); let begin=28+schema.output.json_bytes as usize+view.byte_offset as usize; let end=begin+view.byte_length as usize; let expected=br#"{"version":1,"edges":[{"id":"rear","curve":{"kind":"line","range":[0.125,0.875],"origin":[-6,0,-1],"direction":[12,0,0]}},{"id":"isolated-arc","curve":{"kind":"ellipse","range":[0,1.5707963267948966],"center":[-4,3,-0.5],"majorAxis":[1,0,0],"minorAxis":[0,1,0]}}]}"#; assert_eq!(&bytes[begin..end],expected); }
  }
}
'''
source=source[:-8]+test+source[-8:]; f.write_text(source)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'; exe=out/'schema-plan-glb-probe'; env=os.environ.copy();env['CARGO_MANIFEST_DIR']=str(root);env['GLB_FIXTURE_DIR']=str((out/'occlusion').resolve());subprocess.run([str(rustc),'--test','--edition=2021',str(f),'-o',str(exe)],check=True,env=env);subprocess.run([str(exe.resolve()),'actual_glbs_parse_and_plan','--nocapture'],check=True,env=env)
