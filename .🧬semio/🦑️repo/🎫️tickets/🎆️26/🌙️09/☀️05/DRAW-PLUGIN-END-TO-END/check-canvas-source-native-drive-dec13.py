"""🧪 Run the mounted paired-sequence drive with an actual original decoder receiver."""
from pathlib import Path
from zipfile import ZipFile
from tempfile import TemporaryDirectory
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
original=ticket/'check-canvas-source-sequence-bridge-dec13.py'
scope={'__file__':str(original)}
prefix=original.read_text().split('\ntry:',1)[0].replace('libdir=generated/"json-bridge-lib"','libdir=generated/"json-bridge-drive-lib"')
exec(compile(prefix,str(original),'exec'),scope)
ns=scope['ns']
body=scope['source'].replace('#[derive(Clone,Copy,Debug)] pub struct CanvasMountedSourceClaim', '#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct CanvasMountedSourceClaim')

def member(archive,suffix):
    name,=(n for n in archive.namelist() if n.endswith(suffix))
    return archive.read(name).decode()

with ZipFile(out/'wgpu-mounted-canvas-private-painter-candidate-dec13.zip') as archive:
    typed=member(archive,'🧺️typed-layers/🦀️.rs')
    native=member(archive,'🧺️typed-layers/🧷️native/🦀️.rs')
start=body.index('mod canvas_typed_layers {')
end=body.index('mod canvas_raster_sources {',start)
body=body[:start]+'mod canvas_typed_layers {\n'+typed+'\n}\nmod canvas_paired_native {\n'+native+'\n}\n'+body[end:]
with ZipFile(out/'wgpu-canvas-source-native-drive-dec13.zip') as archive:
    bridge=member(archive,'🌉️source-bridge/🦀️.rs')
    drive=member(archive,'🔁️native-drive/🦀️.rs')
anchor='#[path = "🔁️native-drive/🦀️.rs"]\nmod native_drive;'
assert bridge.count(anchor)==1
bridge=bridge.replace(anchor,'mod native_drive {\n'+drive+'\n}')
start=body.index('mod bridge {\n')
end=body.index('mod bridge_tests {',start)
body=body[:start]+'mod bridge {\n'+bridge+'\n}\n'+body[end:]
start=body.index(' for _ in 0..100000 {if bridge.ready(){break}job.turn_with_decoder')
end=body.index('\n assert!(bridge.ready());',start)
body=body[:start]+''' let mut faults=bridge::CanvasSourceNativeRefusals::default();
 let mut progress_count=0;
 for _ in 0..100000 {
     if bridge.ready(){break;}
     let (state,progress)=job.turn_with_decoder(STOCK,&mut decoder,|cx|
         bridge.drive_original_step(&mut faults,demand,100000,8,cx)
     ).unwrap();
     assert_ne!(state,bridge::CanvasSourceNativeStep::Refused);
     progress_count+=usize::from(progress);
 }
 assert!(progress_count>0);
 assert!(faults.scope.is_none()&&faults.action.is_none());'''+body[end:]
anchor=" assert!(bridge.ready());assert_eq!(bridge.rasters_mut().is_none(),absent);"
assert body.count(anchor)==1
body=body.replace(anchor,anchor+'\n'+(ticket/'check-canvas-source-decoded-takeover-dec13.rs').read_text())
test=(ticket/'check-canvas-source-native-recovery-dec13.rs').read_text()
existing=(ticket/'check-canvas-source-sequence-bridge-dec13.rs').read_text()
i=existing.rindex(' job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.begin_close_original(e))')
close=existing[i:].rsplit('\n }',1)[0]
body=body.rstrip()
assert body.endswith('}')
body=body[:-1]+test+close+'\n}\n}\n'
body+='\nfn canvas_source_owners_are_send() { fn check<T:Send>() {} check::<bridge::CanvasSourceSequenceBridge>(); check::<bridge::CanvasSourceNativeRefusals>(); check::<bridge::CanvasDecodedSource>(); }\n'
with TemporaryDirectory(prefix='sd-',dir=out) as folder:
    scratch=Path(folder)
    binary=scratch/('drive.exe' if sys.platform=='win32' else 'drive')
    rsp=scratch/'args.rsp'
    try:
        subprocess.run(ns['rust']+['--edition=2021','--crate-type=rlib','--crate-name','semio_framework_pack_json_core',
                       '-C','metadata=wgpurestartdec13','@'+str(ns['pack_rsp']),'-','-o',str(ns['library'])],
                       input=ns['root_source'],text=True,check=True)
        rsp.write_text('\n'.join(ns['paths'])+'\n')
        subprocess.run(ns['rust']+['--edition=2024','--test','-A','warnings','@'+str(rsp),'-','-o',str(binary)],
                       input=body,text=True,check=True)
        subprocess.run([str(binary.resolve()),'--nocapture','bridge_tests'],check=True)
    finally:
        for path in (ns['library'],ns['patched'],ns['pack_rsp']):path.unlink(missing_ok=True)
        ns['libdir'].rmdir()
