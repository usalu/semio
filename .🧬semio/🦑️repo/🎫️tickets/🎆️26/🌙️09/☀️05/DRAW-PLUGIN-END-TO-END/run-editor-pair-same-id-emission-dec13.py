"""🧪 Link the staged Editor pair into the existing mounted native assembly."""
from pathlib import Path
import hashlib,json,os,re,subprocess,zipfile
p=Path(__file__).parent.resolve();g=p/'🗑️generated';pc=g/'pc';out=g/'ee';out.mkdir(exist_ok=True)
def sha(q):return hashlib.sha256(q.read_bytes()).hexdigest()
root=pc/'mounted/🦀️.rs';unit=pc/'mounted/🧪️tests/🔬️unit/🦀️.rs';rsp=pc/'semio_s_artifact_draw_drawing_scene_mounted.rsp';archive=g/'draw-editor-stable-pair-dec13.zip'
assert sha(root)=='e345728c82621df7c7ba0ab26d6127bd56b309a64df09e0074ae353d87143d55' and sha(unit)=='2926115f22a237c7ea9d3c4b813532635bd2520c84dffd7d49422c38b455ac3a' and sha(rsp)=='29d245bd753936572022e68afb41b57aaf034de518b37b7cad39577430d34ef9'
assert sha(archive)=='581a20f01a53ca44a57f0dc13dfcb36ea79826db498383a7ffa0b27ff1edb511'
with zipfile.ZipFile(archive) as z:
 for key,dst in [('🧵️mounted/🦀️.rs','root.rs'),('🧮candidate-json/🦀️.rs','candidate.rs'),('📃scene-json-source/🦀️.rs','source.rs')]:
  member=next(n for n in z.namelist() if n.endswith(key));(out/dst).write_bytes(z.read(member))
wrapper=out/'tests.rs';wrapper.write_text('include!("'+str(unit)+'");\ninclude!("'+str(p/'editor-pair-same-id-emission-dec13.rs')+'");\n')
s=(out/'root.rs').read_text();mapping={'🧮candidate-json/🦀️.rs':out/'candidate.rs','📃scene-json-source/🦀️.rs':out/'source.rs','🧪️tests/🔬️unit/🦀️.rs':wrapper}
s=re.sub(r'#\[path\s*=\s*"([^"/][^" ]*)"\]',lambda m:'#[path="'+str(mapping.get(m.group(1),pc/'mounted'/m.group(1)))+'"]',s)
cmd=['repo','tools','exec','--light','rustc','--','--edition=2024','--crate-name','semio_s_artifact_draw_drawing_scene_mounted','-A','warnings','--emit=link','-C','debuginfo=0','-C','strip=debuginfo','-o',str(out/'mounted-test'),'-','@'+str(rsp),'--test']
subprocess.run(cmd,input=s,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('binary sha256',sha(out/'mounted-test'),flush=True)
manifest=Path.cwd()/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust';env={**os.environ,'RUST_MIN_STACK':'8388608','CARGO_MANIFEST_DIR':str(manifest),'DRAW_ARTBOARD_METERED_CASES':str(p/'artboard-metered-cases-dec12.json'),'DRAW_EXPECT_ASSET_ID':'1'}
for pattern in ('mounted_editor_pair_emits_same_id_replacement',):
 run=subprocess.run([str(out/'mounted-test'),pattern,'--nocapture','--test-threads=1'],check=True,timeout=120,env=env,text=True,capture_output=True)
 print(run.stdout,flush=True)
 lines=[line.split('DRAW_EDITOR_PAIR=',1)[1] for line in run.stdout.splitlines() if 'DRAW_EDITOR_PAIR=' in line]
 assert len(lines)==1 and '1 passed; 0 failed' in run.stdout
 result=json.loads(lines[0]); payload={key:[result[key]['layers'],result[key]['sources']] for key in ('old','new')}
 dest=g/'editor-pair-same-id-pixels-input-dec13.json';dest.write_text(json.dumps(payload,ensure_ascii=False));print('payload sha256',sha(dest),flush=True)
 meta=g/'editor-pair-same-id-digests-dec13.json';meta.write_text(json.dumps(result,ensure_ascii=False));print('metadata sha256',sha(meta),flush=True)
