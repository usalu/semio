from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-protected-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='d9ba43bc8bf22ef5d61b325f40ff9737e40c210a6469ea3512695a474f4ccc7f'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    name=next(n for n in z.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))
    path=name.removeprefix('tree/')
    old=z.read(name).decode()
new=old
def change(a,b):
    global new
    assert new.count(a)==1,(a,new.count(a))
    new=new.replace(a,b,1)
change('    native_frame_receipt_attempted: bool,\n    phase:', '''    native_frame_receipt_attempted: bool,
    #[cfg(not(target_arch="wasm32"))]
    native_frame_paint: Option<semio_ui_wgpu_engine_surface::UiFrameStep>,
    #[cfg(not(target_arch="wasm32"))]
    native_favor_frame: bool,
    phase:''')
change('self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return false }', 'self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted || self.native_frame_paint.is_some() { return false }')
change('''        if self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked); }
        #[cfg(not(target_arch="wasm32"))]
        if self.native_decoder.has_refusals()''','''        if self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked); }
        #[cfg(not(target_arch="wasm32"))]
        if self.native_frame_paint.is_some() {
            let bytes=std::mem::size_of::<Option<semio_ui_wgpu_engine_surface::UiFrameStep>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))? { return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress::default()}); }
            self.native_frame_paint=None;
            return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}});
        }
        #[cfg(not(target_arch="wasm32"))]
        if self.native_decoder.has_refusals()''')
start=new.index('                let mut scene_host = FrameworkSceneHost {',new.index('let progress_before = engine.paint_frame_progress'))
end=new.index('                match paint {',start)
legacy=new[start:end]
host_end=legacy.index('                let (paint, receipt) = engine.frame_into_step')
host=legacy[:host_end]
host=host.replace('''                    #[cfg(not(target_arch="wasm32"))]
                    producer_failure: Some(cursor.native_decoder.producer_failure_slot_mut()),
                    #[cfg(target_arch="wasm32")]
                    producer_failure: None,''','''                    producer_failure: Some(producer_failure),''')
assert 'cursor.native_decoder.producer_failure_slot_mut()' not in host
host=host.replace('managed_enabled: false','managed_enabled: true').replace('original_step: &mut *step','original_step: &mut *original_step')
assert 'managed_enabled: true' in host and 'original_step: &mut *original_step' in host
branch=(ticket/'canvas-managed-frame-loan-dec13.rs').read_text()
branch=branch.replace('HOST_CONSTRUCTION',host.rstrip()).replace('LEGACY_PAINT_WASM',legacy+'                    paint').replace('LEGACY_PAINT',legacy+'                    paint')
assert 'HOST_CONSTRUCTION' not in branch and 'LEGACY_PAINT' not in branch
new=new[:start]+branch+new[end:]
new+='''\n/// 🔐 Keeps managed paint held until candidate-source and recovery proof are installed.
#[cfg(not(target_arch="wasm32"))]
fn managed_canvas_paint_loan_enabled()->bool{false}
'''
stage={'version':1,'id':'wgpu-canvas-managed-frame-loan-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['managed_canvas_paint_loan_enabled remains false until candidate witness, same-source recovery and full renderer checks','an interrupted receipt settlement blocks closure until original-source reconciliation']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
