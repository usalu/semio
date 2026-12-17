from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-current-owner-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='89fd39e82aff5a2052b7f0d7abd7cff3797fd154cbad0f71636454d72e5d00dc'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'));name=next(n for n in z.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'));path=Path(name.removeprefix('tree/'));old=z.read(name).decode()
source=(ticket/'canvas-frame-producer-partition-dec13.rs').read_text();new=old
def change(a,b):
    global new
    assert new.count(a)==1,(a,new.count(a))
    new=new.replace(a,b,1)
change('    producer: Option<Box<dyn UiDocumentProducerRetirement>>,\n    phase:', '    producer: Option<Box<dyn UiDocumentProducerRetirement>>,\n    #[cfg(not(target_arch="wasm32"))]\n    native_decoder: CanvasFrameDecoderOwner,\n    phase:')
change('    pub fn retirement_is_empty(&self) -> bool { self.producer.is_none() }', '''    pub fn retirement_is_empty(&self) -> bool {
        if self.producer.is_some() { return false }
        #[cfg(not(target_arch="wasm32"))]
        if !self.native_decoder.terminal_is_empty() { return false }
        true
    }

    /// 🧺 Borrows the decoder that lives with this document frame cursor.
    #[cfg(not(target_arch="wasm32"))]
    pub fn frame_decoder_mut(&mut self) -> &mut CanvasFrameDecoderOwner { &mut self.native_decoder }''')
change('        let Some(producer) = self.producer.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }); };', '''        if self.producer.is_none() {
            #[cfg(not(target_arch="wasm32"))]
            { return self.native_decoder.close_original_step(cx); }
            #[cfg(target_arch="wasm32")]
            { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }); }
        }
        let producer = self.producer.as_mut().expect("checked document producer");''')
new+='\n'+source
stage={'version':1,'id':'wgpu-canvas-frame-producer-partition-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{str(path):manifest['bases'][str(path)]},'dependencies':{str(path):sha256(old.encode()).hexdigest()},'requires':['mounted cursor must own output and refusal slots, alternate priority and invoke this helper']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+str(path):new.encode()}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest(),'source',sha256(source.encode()).hexdigest())
