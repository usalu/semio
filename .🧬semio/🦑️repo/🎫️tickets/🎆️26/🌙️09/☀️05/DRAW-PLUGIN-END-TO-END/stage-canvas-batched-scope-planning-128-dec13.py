"""🔢 Stage bounded Canvas planning inside the same original effect."""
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
    suffixes=('compact-scope-build/🦀️.rs','painter-prepare/🦀️.rs')
    paths=[next(name for name in archive.namelist() if name.endswith(suffix)).removeprefix('tree/') for suffix in suffixes]
    original={path:archive.read('tree/'+path).decode() for path in paths}

def replace(text,before,after):
    assert text.count(before)==1, before
    return text.replace(before,after,1)

anchor='    /// 📦 Transfers the still-matched immutable layers and sealed scope backing together.'
build=replace(original[paths[0]],anchor,"    /// 🔢 Advances bounded planning under one original Work receipt.\n    pub fn step_original_batch(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)\n        -> Result<(CanvasScopeBuildStep,RetainedCloneProgress),semio_framework_value::ValueError> {\n        const STEPS_PER_EFFECT:usize=128;\n        let grant=effect.grant();\n        let mut total=RetainedCloneProgress::default();\n        for _ in 0..STEPS_PER_EFFECT {\n            let mut run=|| {\n                let remaining=RetainedCloneGrant {\n                    maximum_items:grant.maximum_items-total.copied_items,\n                    maximum_copy_bytes:grant.maximum_copy_bytes-total.copied_bytes,\n                    maximum_capacity_bytes:grant.maximum_capacity_bytes-total.retained_capacity_bytes,\n                    maximum_release_bytes:grant.maximum_release_bytes-total.released_bytes,\n                    maximum_depth:grant.maximum_depth,\n                };\n                let work=effect.remaining_work_units()?;\n                self.step_original(&mut effect.reborrow(remaining,work)?)\n            };\n            let (step,progress)=run().map_err(|error| {\n                let progress=total.saturating_add(error.retained_progress());\n                error.with_retained_progress(progress)\n            })?;\n            total=total.checked_add(progress)?;\n            if !matches!(step,CanvasScopeBuildStep::Pending) || progress==RetainedCloneProgress::default()\n                || effect.actual().is_some()\n            {\n                return Ok((step,total));\n            }\n        }\n        Ok((CanvasScopeBuildStep::Pending,total))\n    }\n\n"+anchor)
prepare=replace(original[paths[1]],'    /// 🎨 Builds or moves exactly one private scope or painter action into funded caller storage.','    /// 🎨 Advances bounded planning or moves one private owner into funded caller storage.')
prepare=replace(prepare,'active.step_original(effect)?','active.step_original_batch(effect)?')
name='wgpu-canvas-batched-scope-planning-128-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path] for path in paths},
    dependencies={path:sha256(original[path].encode()).hexdigest() for path in paths},
    requires=['prove source ledger conservation and mounted producer completion before activation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    files={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
        'tree/'+paths[0]:build.encode(),'tree/'+paths[1]:prepare.encode()}
    for key,value in sorted(files.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
