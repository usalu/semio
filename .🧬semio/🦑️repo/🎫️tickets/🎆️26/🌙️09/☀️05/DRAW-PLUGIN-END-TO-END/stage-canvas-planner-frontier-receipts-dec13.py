"""🔢 Charge the Canvas planner state touched by each step."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-paint-route-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='bd96b77d0e2901836f98e2091067251281e8e2b93106ea5e3093fdf83388b459'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    suffixes=('indexed-scope-planner/🦀️.rs',)
    paths=[next(name for name in archive.namelist() if name.endswith(suffix)).removeprefix('tree/') for suffix in suffixes]
    original={path:archive.read('tree/'+path).decode() for path in paths}

def replace(text,before,after):
    assert text.count(before)==1, before
    return text.replace(before,after,1)

anchor='    /// 🛑 Stops planning without releasing the original input or index.'
planner=replace(original[paths[0]],anchor,"    fn step_copy_bytes(&self) -> usize {\n        use Phase::*;\n        let word=size_of::<usize>();\n        let flag=size_of::<bool>();\n        let index=size_of::<Option<IndexEntry>>();\n        let group=size_of::<CanvasGroupIndex>();\n        let prior=size_of::<Option<usize>>();\n        let frontier=match self.phase {\n            Count => 3*word+2*flag,\n            Allocate => size_of::<Option<NonNull<MaybeUninit<Option<IndexEntry>>>>>(),\n            Initialize => index+word,\n            ValidateLayer => 2*word+prior+flag,\n            Group => 3*word+prior+size_of::<u64>()+flag,\n            Hash => word+size_of::<u64>(),\n            Probe => 2*index+3*word,\n            Ancestor => 2*index+word,\n            EmitLayer | Close | NodeEnd | CloseAll => word,\n            Open => group+word+flag,\n            Compare(..) => index+word,\n            Common | NodeBegin | Paint | Done | Rejected | Cancelled => 0,\n        };\n        size_of::<Phase>()+size_of::<Option<CanvasIndexedPlanError>>()\n            +size_of::<CanvasIndexedPlanStep>()+size_of::<RetainedCloneProgress>()+word+frontier\n    }\n\n"+anchor)
planner=replace(planner,'maximum_copy_bytes: size_of::<Self>().checked_add(128)?','maximum_copy_bytes: self.step_copy_bytes()')
name='wgpu-canvas-planner-frontier-receipts-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path] for path in paths},
    dependencies={path:sha256(original[path].encode()).hexdigest() for path in paths},
    requires=['prove source ledger conservation and mounted producer completion before activation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    files={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
        'tree/'+paths[0]:planner.encode()}
    for key,value in sorted(files.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
