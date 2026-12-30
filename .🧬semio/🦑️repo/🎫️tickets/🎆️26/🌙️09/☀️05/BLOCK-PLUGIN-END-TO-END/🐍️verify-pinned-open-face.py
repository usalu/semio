"""🧊️ Build real Block BRep carrier fixtures from live source and a pinned native graph."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json,os,re,subprocess,hashlib
root=Path.cwd();ticket=Path(__file__).parent
build=Path('/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build')
hub=root/'✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep';tests=(hub/'🧪️tests/🦀️.rs').read_text()
fp=build/'semio-s-plugin-block-hubs/d5c0b2820036dea4/fingerprint/lib-semio_s_plugin_block_hubs.json';ids={r[1]:r[3] for r in json.loads(fp.read_text())['deps']}
testfp=build/'semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json';ids['serde_json']=next(r[3] for r in json.loads(testfp.read_text())['deps'] if r[1]=='serde_json')
index={}
for f in build.glob('*/*/fingerprint/lib-*'):
 if not f.suffix:
  x=f.read_text()
  if len(x)==16:index[int.from_bytes(bytes.fromhex(x),'little')]=f
flags=[]
for alias,identity in ids.items():
 stamp=index[identity];base=stamp.parent.parent/'out';prefix=f"lib{stamp.name[4:].replace('-', '_')}-{stamp.parent.parent.name}";artifact=next((x for x in base.glob(prefix+'.*') if x.suffix in ('.rlib','.dylib','.so','.dll')),None);assert artifact;flags+=['--extern',f'{alias}={artifact}'];meta=artifact.with_suffix('.rmeta')
 if meta.exists():flags+=['--extern',f'{alias}={meta}']
funcs=[]
for name in ['polygon']:
 i=tests.index('fn '+name+'(');j=tests.index('\n}',i)+2;funcs.append(tests[i:j].replace('include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")', 'include_str!(' + json.dumps(str(root/'✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json'),ensure_ascii=False) + ')'))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='pinned-carriers-',dir=generated) as raw:
 d=Path(raw);deps=d/'deps';deps.mkdir()
 for a in build.glob('*/*/out/*'):
  if a.suffix in {'.rlib','.rmeta','.so','.dylib','.dll','.a'}:
   link=deps/a.name
   if not link.exists():link.symlink_to(a)
 test=r'''
use super::*;
use std::collections::HashMap;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge,BrepFace,BrepLoop,BrepLoopEdge,BrepVertex};
use crate::pack::snapshot::ArtifactPack;
'''+'\n'.join(funcs)+r'''
pub fn generate() {
 let source=polygon("positions");
 let admitted=admit("triangle-source","mm","right-handed-z-up",source.clone()).unwrap();
 let pack=source.encode_pack();assert_eq!(SemioBrepSnapshot::decode_pack(&pack).unwrap(),source);
 let carrier=encode_source_carrier("triangle-source",Unit::Millimetre,Frame::ZUp,&pack).unwrap();
 let mut job=PreviewJob::start(admitted).unwrap();
 for _ in 0..1000 {if job.step(1).unwrap().phase==Phase::Complete {break}}
 let preview=job.finish().unwrap();
 assert_eq!(preview.indices().len(),3);
 println!("OPEN_POSITIONS {:?}",preview.positions());
 println!("OPEN_NORMALS {:?}",preview.normals());
 println!("OPEN_INDICES {:?}",preview.indices());
 let output_dir=std::env::var("BREP_CARRIER_OUTPUT").unwrap();
 std::fs::write(std::path::Path::new(&output_dir).join("pinned-open-face.sbrep"),&carrier).unwrap();
 println!("OPEN_CARRIER {}",carrier.len());
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let original=carrier.clone();
    let mut input = Some(original.clone());
    let grant = RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    };
    let mut wallet = AuthoringWallet::new(RetainedCloneGrant { maximum_items: 16384, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, ..grant }, 1 << 28);
    macro_rules! paid {
        ($work:expr) => {{
            let (turn, _) = wallet.run_settled(grant, 4096, |effect| {
                let result = ($work)(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).unwrap().unwrap();
            turn.result.unwrap()
        }};
    }
    let (owner, progress) = paid!(|effect| SourceCarrierPreparation::start(&mut input, 8, effect));
    wallet.post(progress).unwrap();
    let mut owner = owner.unwrap();
    for _ in 0..96 {
        if owner.ready() { break; }
        let progress = paid!(|effect| owner.step(8, effect));
        wallet.post(progress).unwrap();
    }
    let (carrier, progress) = paid!(|effect| owner.take(8, effect));
    wallet.post(progress).unwrap();
    let carrier = carrier.unwrap();
    let (preview, progress) = paid!(|effect| InlineBrepPreview::admit(&carrier, &source, 8, effect));
    wallet.post(progress).unwrap();
    let mut preview = preview.unwrap();
    for _ in 0..256 {
        if preview.ready() { break; }
        let progress = paid!(|effect| preview.step(&carrier, &source, 8, effect));
        wallet.post(progress).unwrap();
    }
    let (output, progress) = paid!(|effect| preview.take(&carrier, &source, 8, effect));
    wallet.post(progress).unwrap();
    let output = output.expect("complete attached preview");
 std::fs::write(std::path::Path::new(&output_dir).join("pinned-open-face.glb"), &output).unwrap();
 println!("OPEN_GLB {}",output.len());
}
'''
 module=d/'fixture.rs';module.write_text(test)
 live=(hub/'🦀️.rs').read_text();live=re.sub(r'#\[path = "([^\"]+)"\]',lambda m:'#[path = "'+str(hub/m[1])+'"]',live);live += '\n#[path="'+str(module)+'"] mod pinned_fixture; pub use pinned_fixture::generate;\n'
 hubfile=d/'hub.rs';hubfile.write_text(live);entry=d/'main.rs';entry.write_text('pub extern crate pack; #[path="'+str(hubfile)+'"] mod brep; fn main(){brep::generate();}')
 subprocess.run(['rustc','--edition=2021','-Awarnings','-L',f'dependency={deps}',*flags,str(entry),'-o',str(d/'carrier')],check=True)
 env=os.environ.copy();env['BREP_ADMISSION_FIXTURE']=str(root/'✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json');env['BREP_SPHERE_FIXTURE']=str(root/'✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json');env['BREP_CARRIER_OUTPUT']=str(generated);env['RUST_MIN_STACK']='16777216'
 subprocess.run([str(d/'carrier')],env=env,check=True)

p=generated/"pinned-open-face.sbrep"; print(f"OPEN_FACE_CARRIER {p.resolve()} {p.stat().st_size} {hashlib.sha256(p.read_bytes()).hexdigest()}")
