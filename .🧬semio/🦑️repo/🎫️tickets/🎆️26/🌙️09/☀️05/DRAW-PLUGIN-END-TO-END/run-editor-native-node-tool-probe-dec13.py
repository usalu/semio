"""🧪 Probe the cached real Editor tool with direct resolved point targets."""
from pathlib import Path
import hashlib,os,subprocess
p=Path(__file__).parent.resolve();g=p/'🗑️generated';out=g/'ng';out.mkdir(exist_ok=True)
b=Path('.cache/b/r/m/u/l/p43afb/debug/build'); names=['semio_s_artifact_draw_drawing_editor_tool','semio_s_artifact_draw_drawing_model','semio_s_artifact_draw_drawing_geometry','semio_s_artifact_draw_drawing_transform','semio_s_artifact_draw_drawing_mutations']
rsp=(g/'pc/semio_s_artifact_draw_drawing_scene_mounted.rsp').read_text().splitlines();args=[]
for i in range(len(rsp)-1):
 if rsp[i]=='-L':args.extend(rsp[i:i+2])
for name in names:
 values=list((b/name.replace('_','-')).glob('*/out/lib'+name+'-*.rlib'));assert len(values)==1,(name,values);args.extend(['--extern',name+'='+str(values[0].resolve()),'--extern',name+'='+str(values[0].with_suffix('.rmeta').resolve())]);print(name,hashlib.sha256(values[0].read_bytes()).hexdigest(),flush=True)
args+=['--edition=2024','-A','warnings','--emit=link','-C','debuginfo=0','-C','strip=debuginfo','-o',str(out/'probe'),str(p/'editor-native-node-tool-probe-dec13.rs')];(out/'probe.rsp').write_text('\n'.join(args)+'\n');subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(out/'probe.rsp')],check=True,timeout=120)

print('binary sha256',hashlib.sha256((out/'probe').read_bytes()).hexdigest(),(out/'probe').stat().st_size,flush=True)
subprocess.run([str(out/'probe')],check=True,timeout=30)
