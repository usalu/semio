from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-admission-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='bff324e0056695647d7a4c616c527d788dfe3976f7c60bc9b23c1f03a17675e7'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    endings=('🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs','🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs','🧾️frame-build/🦀️.rs')
    names=[next(n for n in z.namelist() if n.endswith(e)) for e in endings]
    old={n.removeprefix('tree/'):z.read(n).decode() for n in names}
child_path,panels_path,frame_path=[n.removeprefix('tree/') for n in names]
child,panels,frame=(old[p] for p in (child_path,panels_path,frame_path))
def change(source,a,b):
    assert source.count(a)==1,(a,source.count(a))
    return source.replace(a,b,1)
child=change(child,'    pub document: UiDocumentFrameCursor,','''    pub document: UiDocumentFrameCursor,
    #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
    pub canvas_limits: Option<semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits>,
    #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
    pub canvas_pending: Option<Box<dyn semio_renderer_wgpu_ui_engine::retained_document_consumer::UiDocumentProducerRetirement>>,
    #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
    pub canvas_admission_fault: bool,''')
child+='\n'+(ticket/'canvas-shell-producer-admission-dec13.rs').read_text()
panels=panels.replace('self.child.document.retirement_is_empty()','self.child.document_owners_empty()')
panels=panels.replace('cursor.child.document.retirement_is_empty()','cursor.child.document_owners_empty()')
panels=panels.replace('cursor.child.document.reset_original_step(cx)','cursor.child.reset_document_owners_original_step(cx)')
panels=panels.replace('cursor.document.retirement_is_empty()','cursor.document_owners_empty()')
panels=panels.replace('cursor.document.reset_original_step(cx)','cursor.reset_document_owners_original_step(cx)')
needle='''                let controller = self.docs.window_document_session(&window_id, &self.plugins).map(|session| session.app.controller_id.clone()).unwrap_or_else(|| if window_id == "spawned" { String::new() } else { self.docs.document_controller_id(&self.plugins) });'''
branch='''                #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
                {
                    if cursor.canvas_admission_fault { return false; }
                    if cursor.canvas_limits.is_some() || cursor.canvas_pending.is_some() {
                        if cursor.window.as_ref().map(|window|window.as_str()) != Some(window_id.as_str()) { cursor.canvas_admission_fault = true; return false; }
                        match cursor.document.install_canvas_producer_original_step(&mut cursor.canvas_limits, &mut cursor.canvas_pending, cx) {
                            Ok(_) => return false,
                            Err(error) => {
                                *cursor.document.frame_decoder_mut().failure_slot_mut() = Some(error);
                                cursor.canvas_admission_fault = true;
                                return false;
                            }
                        }
                    }
                }
'''
panels=change(panels,needle,branch+needle)
frame=change(frame,'self.chrome.child.document.retirement_is_empty()', 'self.chrome.child.document_owners_empty()') if frame.count('self.chrome.child.document.retirement_is_empty()')==1 else frame.replace('self.chrome.child.document.retirement_is_empty()','self.chrome.child.document_owners_empty()')
frame=change(frame,'self.chrome.child.document.close_original_step(cx)','self.chrome.child.close_document_owners_original_step(cx)')
new={child_path:child,panels_path:panels,frame_path:frame}
stage={'version':1,'id':'wgpu-canvas-shell-admission-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['opt-in caller must supply limits at current window phase 4 under its original Source','managed scene paint remains gated','receipt recovery and full renderer integration remain open']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
