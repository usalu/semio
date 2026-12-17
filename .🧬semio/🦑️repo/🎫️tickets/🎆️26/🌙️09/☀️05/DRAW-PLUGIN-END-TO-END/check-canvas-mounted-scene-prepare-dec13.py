"""🧪 Run the exact mounted pointer-to-camera path on the native Job fixture."""
from pathlib import Path
from zipfile import ZipFile
from tempfile import TemporaryDirectory
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
original=ticket/'check-canvas-private-scene-prepare-dec13.py'
scope={'__file__':str(original)}
prefix=original.read_text().split('\ntry:',1)[0].replace('mounted="--mounted" in sys.argv','mounted=True')
exec(compile(prefix,str(original),'exec'),scope)
body=scope['source']

def member(archive,suffix):
    path,=(n for n in archive.namelist() if n.endswith(suffix))
    return archive.read(path).decode()

with ZipFile(out/'wgpu-mounted-canvas-private-painter-candidate-dec13.zip') as archive:
    acquire=member(archive,'📥️source-acquire/🦀️.rs')
    pointer=member(archive,'📥️source-acquire/🪪️pointer/🦀️.rs')
    camera=member(archive,'📥️source-acquire/🪪️pointer/📷️camera/🦀️.rs')
utilities=acquire[acquire.index('fn pay('):acquire.index('impl CanvasMountedSourceAcquire')]
pointer=pointer.replace('#[path = "📷️camera/🦀️.rs"]\npub mod camera;',
                        'pub mod camera {\n'+camera+'\n}')
anchor='\n}\npub mod scene_slots{'
assert body.count(anchor)==1
support='''use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect,ValueError};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasSourceAcquireStep{Pending,Ready,Stale,Invalid,Closed}
'''
body=body.replace(anchor,'\n'+support+utilities+'\npub mod pointer {\n'+pointer+'\n}'+anchor)
with ZipFile(out/'wgpu-canvas-mounted-scene-prepare-dec13.zip') as archive:
    handoff=member(archive,'🤝️handoff/🦀️.rs')
    scene=member(archive,'🤝️handoff/📷️scene/🦀️.rs')
start=handoff.index('pub(super) fn original')
end=handoff.index('fn covers(',start)
body+='\nmod handoff {use super::*; use semio_framework_job::{StepContext,OriginalTurnFailure};\n'+handoff[start:end]
body+='\npub mod scene_prepare {\n'+scene+'\n}}\n'
body+=(ticket/'check-canvas-mounted-scene-prepare-dec13.rs').read_text()
with TemporaryDirectory(prefix='sp-',dir=out) as folder:
    scratch=Path(folder)
    rsp=scratch/'args.rsp'
    rsp.write_text('\n'.join(scope['paths'])+'\n')
    binary=scratch/('scene.exe' if sys.platform=='win32' else 'scene')
    subprocess.run(scope['rust']+['--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],
                    input=body,text=True,check=True)
    subprocess.run([str(binary),'--nocapture'],check=True)
