from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-candidate-reconciled-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='11393ce285686acdbe3fbbac69d66d11ec18be35c6122290b30e4a8c1eb6eb36'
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
change('        if self.producer.is_none() {\n            #[cfg(not(target_arch="wasm32"))]', '''        #[cfg(not(target_arch="wasm32"))]
        if self.native_decoder.has_refusals() { return self.native_decoder.close_refusals_original_step(cx); }
        if self.producer.is_none() {
            #[cfg(not(target_arch="wasm32"))]''')
change('            let step = producer.close_original_step(cx)?;', '''            #[cfg(not(target_arch="wasm32"))]
            let step = if self.native_decoder.is_admitted() {
                let requested = cx.retained_grant();
                let (decoder, scope, receipt, inner, _, _) = self.native_decoder.turn_parts_mut().expect("retired decoder refusals");
                let outcome = cx.lend_same_source_decoder_turn(decoder, requested, scope, receipt, |child| producer.close_original_step(child));
                let step = match outcome {
                    Ok((Ok(step), _, _)) => step,
                    Ok((Err(error), _, _)) | Err(error) => { *inner = Some(error); return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() }); }
                };
                if scope.is_some() || receipt.is_some() { return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
                step
            } else { producer.close_original_step(cx)? };
            #[cfg(target_arch="wasm32")]
            let step = producer.close_original_step(cx)?;''')
change('    /// ♻️ Returns refusals one paid frontier at a time, then closes the decoder on its original Source.\n    pub fn close_original_step(&mut self,cx:&mut semio_framework_job::StepContext<\'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{', '''    /// ♻️ Returns refusals before using the decoder again.
    pub fn has_refusals(&self)->bool{self.scope_refusal.is_some()||self.receipt_refusal.is_some()||self.frame_receipt_refusal.is_some()||self.original_failure.is_some()||self.partition_failure.is_some()||self.producer_failure.is_some()||self.value_close.is_some()||self.failure_close.is_some()}
    pub fn close_refusals_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{self.close_impl(cx,false)}
    /// ♻️ Returns refusals one paid frontier at a time, then closes the decoder on its original Source.
    pub fn close_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{self.close_impl(cx,true)}
    fn close_impl(&mut self,cx:&mut semio_framework_job::StepContext<'_>,close_decoder:bool)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{''')
change('        if let Some(decoder)=self.decoder.as_mut(){','        if !close_decoder { return Ok(S::Complete{progress:Default::default()}) }\n        if let Some(decoder)=self.decoder.as_mut(){')
stage={'version':1,'id':'wgpu-canvas-frame-same-source-close-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['managed paint remains disabled pending partition and receipt settlement','recorded-action recovery requires integration with producer recovery frontier']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
