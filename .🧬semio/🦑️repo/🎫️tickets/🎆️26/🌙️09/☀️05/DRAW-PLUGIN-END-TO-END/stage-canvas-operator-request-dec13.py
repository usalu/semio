from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-shell-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='32d377e74944b8c7753e8db0380dd8e4b0159f47907fd7ac32d0dc215938d717'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    name=next(n for n in z.namelist() if n.endswith('🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs'))
    path=name.removeprefix('tree/')
    old=z.read(name).decode()
needle='''        self.opening.advance_icon_export(cx)?;'''
branch='''        #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
        if cursor.phase == ShellChromeFramePhase::MainWindow && cursor.child.phase == 4 {
            if let Some(painter) = certified_canvas_settings(&cursor.child) {
                let Some(limits) = bounded_canvas_operator_limits(cx.retained_grant(), cx.fuel_remaining(), painter) else { return Ok(false); };
                let mut incoming = Some(limits);
                if cursor.child.request_canvas_producer_original_step(&mut incoming, cx)? { return Ok(false); }
            }
        }
'''
assert old.count(needle)==1
new=old.replace(needle,branch+needle,1)+'\n'+(ticket/'canvas-operator-limits-dec13.rs').read_text()
stage={'version':1,'id':'wgpu-canvas-operator-request-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['certified_canvas_settings intentionally returns None until matching candidate source witness and disjoint producer/frame loans are proven','painter settings must come from the retained scene, not defaults','managed scene paint remains gated']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
