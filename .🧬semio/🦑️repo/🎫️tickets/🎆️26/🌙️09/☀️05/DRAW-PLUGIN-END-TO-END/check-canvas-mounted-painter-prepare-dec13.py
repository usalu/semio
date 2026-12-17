"""🧪 Exercise paid painter orchestration with actual compact scope and paid assembler."""
from pathlib import Path
from zipfile import ZipFile
from tempfile import TemporaryDirectory
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
original=ticket/'check-canvas-compact-scope-original-turn-dec13.py'
scope={'__file__':str(original)}
prefix=original.read_text().split('\ntry:',1)[0]
exec(compile(prefix,str(original),'exec'),scope)
with ZipFile(out/'wgpu-canvas-mounted-painter-prepare-dec13.zip') as archive:
    def get(suffix):
        name,=(n for n in archive.namelist() if n.endswith(suffix))
        return archive.read(name).decode()
    build=get('🧰️compact-scope-build/🦀️.rs')
    handoff=get('🖱️scene-interaction/🤝️handoff/🦀️.rs')
    draft=get('🎨️painter-prepare/🦀️.rs')
body=scope['body']
prior=scope['modules']['compact_scope_build']
assert body.count(prior)==1
body=body.replace(prior,build)
body=body.replace('use compact_scope_build::{CanvasCompactScopeBuild,CanvasScopeBuildStep};',
                  'pub use compact_scope_build::{CanvasCompactScopeBuild,CanvasScopeBuildStep};')
start=handoff.index('pub(super) fn original')
end=handoff.index('fn covers(',start)
body+='\nmod handoff {use super::*; use semio_framework_job::{StepContext,OriginalTurnFailure};\n'+handoff[start:end]+'\n}\n'
body+='mod painter_prepare {\n'+draft+'\n}\n'
with ZipFile(out/'wgpu-mounted-canvas-current-owner-candidate-dec13.zip') as archive:
    name,=(n for n in archive.namelist() if n.endswith('🔷️shape-fills-and-render/🦀️.rs'))
    source=archive.read(name).decode()
    start=source.index('    pub fn assemble_original(')
    end=source.index('    /// 🧩 Paints',start)
    body+='\nimpl CanvasGroupPainter{\n'+source[start:end]+'\n}\n'
body+=(ticket/'check-canvas-mounted-painter-prepare-dec13.rs').read_text()
with TemporaryDirectory(prefix='pp-',dir=out) as folder:
    scratch=Path(folder)
    rsp=scratch/'args.rsp'
    rsp.write_text('\n'.join(scope['paths'])+'\n')
    binary=scratch/('painter.exe' if sys.platform=='win32' else 'painter')
    subprocess.run(scope['rust']+['--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],
                    input=body,text=True,check=True)
    subprocess.run([str(binary),'--nocapture'],check=True)
