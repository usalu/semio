from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-canvas-frame-same-source-close-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='880765177db26555207347f461c971b234848b1e07c01c4ea11707163d11ee84'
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
change('    native_decoder: CanvasFrameDecoderOwner,\n    phase:', '''    native_decoder: CanvasFrameDecoderOwner,
    #[cfg(not(target_arch="wasm32"))]
    native_frame_receipt: Option<semio_framework_job::RetainedCloneProgress>,
    #[cfg(not(target_arch="wasm32"))]
    native_frame_receipt_attempted: bool,
    phase:''')
change('        if !self.native_decoder.terminal_is_empty() { return false }', '        if !self.native_decoder.terminal_is_empty() || self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return false }')
change('        if self.native_decoder.has_refusals() { return self.native_decoder.close_refusals_original_step(cx); }', '''        if self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked); }
        #[cfg(not(target_arch="wasm32"))]
        if self.native_decoder.has_refusals() { return self.native_decoder.close_refusals_original_step(cx); }''')
change('                let candidate_document_generation = engine.candidate_tree_revision(window_id);', '''                #[cfg(not(target_arch="wasm32"))]
                let metered_frame = cursor.producer.is_some();
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame {
                    if cursor.native_frame_receipt.is_some() || cursor.native_frame_receipt_attempted || cursor.native_decoder.has_refusals() { cursor.phase = UiDocumentFramePhase::Fault; return false; }
                    let bytes = std::mem::size_of::<Option<semio_framework_job::RetainedCloneProgress>>() + std::mem::size_of::<bool>();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_items - 1 < demand.maximum_items || grant.maximum_copy_bytes.checked_sub(bytes).is_none_or(|left| left < demand.maximum_copy_bytes) { return false; }
                    match step.charge_retained_item(bytes, 0, 0) {
                        Ok(true) => {},
                        Ok(false) => return false,
                        Err(error) => { *cursor.native_decoder.frame_receipt_slot_mut() = Some(error); cursor.phase = UiDocumentFramePhase::Fault; return false; }
                    }
                }
                let grant = step.retained_grant();
                let candidate_document_generation = engine.candidate_tree_revision(window_id);''')
change('                drop(scene_host);\n                if step.consume_retained(receipt).is_err() {\n                    cursor.phase = UiDocumentFramePhase::Fault;\n                    return false;\n                }', '''                #[cfg(not(target_arch="wasm32"))]
                if metered_frame { cursor.native_frame_receipt = Some(receipt); }
                drop(scene_host);
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame { cursor.native_frame_receipt_attempted = true; }
                let settled = step.consume_retained(receipt);
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame {
                    cursor.native_frame_receipt = None;
                    cursor.native_frame_receipt_attempted = false;
                    if let Err(error) = settled { *cursor.native_decoder.frame_receipt_slot_mut() = Some(error); cursor.phase = UiDocumentFramePhase::Fault; return false; }
                } else if settled.is_err() { cursor.phase = UiDocumentFramePhase::Fault; return false; }
                #[cfg(target_arch="wasm32")]
                if settled.is_err() { cursor.phase = UiDocumentFramePhase::Fault; return false; }''')
stage={'version':1,'id':'wgpu-canvas-frame-receipt-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['managed producer invocation remains disabled','receipt retained after unwind requires original-source recovery before cursor can close','partitioned producer and frame loan must store receipt before outer settlement']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
