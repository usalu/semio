from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-source-bridge-contract-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='2f1b011cbad449f99af88f6b19c6c190672164c8e4cec81d0598b49916051a51'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'));name=next(n for n in z.namelist() if n.endswith('🔷️shape-fills-and-render/🦀️.rs'));path=Path(name.removeprefix('tree/'));old=z.read(name).decode()
anchor='    /// 🧩 Paints one plan operation into a caller-owned unpublished candidate.\n';assert old.count(anchor)==1
added='''    /// 🎟️ Moves the sealed scope and sorted sources into a paid private painter owner.
    pub fn assemble_original(
        scoped: &mut Option<(Vec<CanvasLayer>, crate::compact_scope_buffer::CanvasCompactScopeBuffer)>,
        sources: &mut Option<Vec<(String, String)>>,
        target: &mut Option<Self>, viewport: Viewport, inner: Rect,
        item_limit: usize, byte_limit: usize, max_requests: usize, max_source_bytes: usize,
        overlay: bool, checkerboard: bool, empty: bool,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<semio_framework_job::RetainedCloneProgress>, semio_framework_value::ValueError> {
        let (Some((layers, ops)), Some(_)) = (scoped.as_ref(), sources.as_ref()) else { return Ok(None) };
        if target.is_some() { return Ok(None) }
        if !ops.matches_input(layers) { return Err(semio_framework_value::ValueError::invariant("Canvas scope does not bind supplied layers")) }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>()
            + std::mem::size_of::<Option<(Vec<CanvasLayer>, crate::compact_scope_buffer::CanvasCompactScopeBuffer)>>()
            + std::mem::size_of::<Option<Vec<(String, String)>>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None) }
        let (layers, ops) = scoped.take().expect("funded Canvas scope");
        let sources = sources.take().expect("funded Canvas sources");
        *target = Some(Self::new(layers, ops, sources, CanvasRasterRequests::new(max_requests, max_source_bytes), viewport, inner, item_limit, byte_limit, overlay, checkerboard, empty));
        Ok(Some(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

'''
new=old.replace(anchor,added+anchor,1)
stage={'version':1,'id':'wgpu-canvas-paid-painter-assembly-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{str(path):manifest['bases'][str(path)]},'dependencies':{str(path):sha256(old.encode()).hexdigest()},'requires':['scope source ownership and native UI typecheck']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+str(path):new.encode()}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
