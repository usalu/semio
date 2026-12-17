"""📚 Link a focused test against the guarded reconciled mounted test assembly."""
from pathlib import Path
import hashlib,os,re,subprocess
p=Path(__file__).parent.resolve();g=p/'🗑️generated';pc=g/'pc';out=g/'vl';out.mkdir(exist_ok=True)
def sha(q):return hashlib.sha256(q.read_bytes()).hexdigest()
root=pc/'mounted/🦀️.rs';unit=pc/'mounted/🧪️tests/🔬️unit/🦀️.rs';rsp=pc/'semio_s_artifact_draw_drawing_scene_mounted.rsp'
assert sha(root)=='e345728c82621df7c7ba0ab26d6127bd56b309a64df09e0074ae353d87143d55'
assert sha(unit)=='2926115f22a237c7ea9d3c4b813532635bd2520c84dffd7d49422c38b455ac3a'
assert sha(rsp)=='29d245bd753936572022e68afb41b57aaf034de518b37b7cad39577430d34ef9'
fixture=p/'viewer-limit-paged-native-dec13.rs';wrapper=out/'tests.rs';wrapper.write_text('include!("'+str(unit)+'");\ninclude!("'+str(fixture)+'");\n')
s=root.read_text();marker='#[path="🧪️tests/🔬️unit/🦀️.rs"]';assert s.count(marker)==1;s=s.replace(marker,'#[path="'+str(wrapper)+'"]')
s=re.sub(r'#\[path\s*=\s*"([^"/][^" ]*)"\]',lambda m:'#[path="'+str(pc/'mounted'/m.group(1))+'"]',s)
resource=Path.cwd()/'.cache/b/r/m/u/l/p43afb/debug/build/semio-ui-contract-window-resource/e3d5f270a74453b6/out/libsemio_ui_contract_window_resource-e3d5f270a74453b6.rlib';assert resource.is_file()
cmd=['repo','tools','exec','--light','rustc','--','--edition=2024','--crate-name','semio_s_artifact_draw_drawing_scene_mounted','-A','warnings','--emit=link','-C','debuginfo=0','-o',str(out/'mounted-test'),'-','@'+str(rsp),'--extern','semio_ui_contract_window_resource='+str(resource),'--extern','semio_ui_contract_window_resource='+str(resource.with_suffix('.rmeta')),'--test']
subprocess.run(cmd,input=s,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('binary sha256',sha(out/'mounted-test'),flush=True)
manifest=Path.cwd()/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust'
subprocess.run([str(out/'mounted-test'),'mounted_viewer_1024_bounded_page_read_and_close','--nocapture','--test-threads=1'],check=True,timeout=120,env={**os.environ,'RUST_MIN_STACK':'8388608','CARGO_MANIFEST_DIR':str(manifest)})
