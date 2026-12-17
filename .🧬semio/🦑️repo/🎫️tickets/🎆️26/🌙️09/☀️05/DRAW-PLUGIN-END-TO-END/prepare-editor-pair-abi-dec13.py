"""🧩 Replay the checked R2 ABI with the exact staged Editor mounted owner."""
from pathlib import Path
import difflib,hashlib,os,subprocess,zipfile
p=Path(__file__).parent.resolve();g=p/'🗑️generated';prior=g/'vfr4';out=g/'ea';out.mkdir(exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
old=g/'draw-mounted-fully-reconciled-dec13.zip';new=g/'draw-editor-stable-pair-dec13.zip';frame=g/'draw-editor-gesture-frame-dec13.zip'
for f,h in [(old,'bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3'),(new,'581a20f01a53ca44a57f0dc13dfcb36ea79826db498383a7ffa0b27ff1edb511'),(frame,'0be3992dd1f259cbd05f5e999717d2e5a5ec297dc9f06af2fb9856a7f55fa283'),(prior/'mounted.rs','942135c7f37c549a37ac514bf1a5b8b23dcd6bd9a8c8bf4f6234471e619557d5'),(prior/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp','2b9f503af411b9169f38e757c78fa04f46611e2c406dd47e7a72ca84161cc355'),(prior/'libsemio_plugin.rmeta','277fb1c866418ad549f6dc454c74cf5c9e1ca2c2c7d2463611b019b4ae4fea72')]:assert sha(f.read_bytes())==h,f
with zipfile.ZipFile(old) as a,zipfile.ZipFile(new) as b:
 def body(z,suffix):
  member=next(n for n in z.namelist() if n.endswith(suffix));return z.read(member).decode()
 source=(prior/'mounted.rs').read_text()
 for suffix in ('🧮candidate-json/🦀️.rs','📃scene-json-source/🦀️.rs'):
  x=body(a,suffix);y=body(b,suffix);assert source.count(x)==1;source=source.replace(x,y)
 x=body(a,'🧵️mounted/🦀️.rs').splitlines(True);y=body(b,'🧵️mounted/🦀️.rs').splitlines(True)
 groups=list(difflib.SequenceMatcher(None,x,y,autojunk=False).get_grouped_opcodes(3));assert len(groups)==7
 for group in groups:
  left=''.join(x[group[0][1]:group[-1][2]]);right=''.join(y[group[0][3]:group[-1][4]]);assert source.count(left)==1;source=source.replace(left,right)
 assert 'pub fn with_editor_visual' in source
(out/'mounted.rs').write_text(source)
response=(prior/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text();target='libsemio_s_artifact_draw_drawing_scene_mounted.rmeta'
for before,after in [(str(prior/'mounted.rs'),str(out/'mounted.rs')),(str(prior/target),str(out/target))]:assert response.count(before)==1;response=response.replace(before,after)
response=response.replace('--out-dir\n'+str(prior),'--out-dir\n'+str(out));(out/'mounted.rsp').write_text(response)
subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(out/'mounted.rsp')],check=True,timeout=180,env={**os.environ,'TMPDIR':str(out)})
print('mounted',sha((out/target).read_bytes()),'plugin',sha((prior/'libsemio_plugin.rmeta').read_bytes()),flush=True)
