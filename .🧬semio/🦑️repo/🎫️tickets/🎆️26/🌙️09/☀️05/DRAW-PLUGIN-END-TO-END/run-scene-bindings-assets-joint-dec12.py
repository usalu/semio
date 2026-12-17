"""🔬 Check staged preparation, paint and mounted crates with the cached Rust graph."""
from pathlib import Path
import hashlib,os,re,shutil,subprocess,sys,zipfile

ticket=Path(sys.argv[1]).resolve()
scene=Path(sys.argv[2]).resolve()
archive=Path(sys.argv[3]).resolve()
out=Path(sys.argv[4]).resolve()
out.mkdir(exist_ok=True)
g=ticket/'🗑️generated'
root=Path.cwd()
base=root/'.cache/b/r/m/u/l/p43afb/debug/build'
rsp=(g/'draw-worker-real.rsp').read_text().splitlines()
known={v.split('=',1)[0]:Path(v.split('=',1)[1]) for v in rsp if v.startswith('semio_') and '=' in v}
for line in Path('.cache/draw-trace-prep/probe.rsp').read_text().splitlines():
    if line.startswith('semio_') and '=' in line:
        key,value=line.split('=',1)
        known.setdefault(key,Path(value))
search=[token for i,v in enumerate(rsp[:-1]) if v=='-L' for token in ('-L',rsp[i+1])]
search+=['-L','dependency='+str(out)]
rust=['repo','tools','exec','--light','rustc','--']

def dependency_names(manifest):
    body=manifest.read_text().split('[dependencies]',1)[1].split('\n[',1)[0]
    return re.findall(r'^([a-zA-Z0-9_-]+)\s*=(?![^\n]*optional\s*=\s*true)',body,re.M)

def library(key):
    if key in overrides:
        return overrides[key]
    if key in known:
        return known[key]
    folder=base/key.replace('_','-')
    found=list(folder.glob('*/out/lib'+key+'-*.rmeta')) or list(folder.glob('*/out/lib'+key+'-*.dylib'))
    if len(found)!=1:
        raise RuntimeError(f'{key} candidates {found}')
    return found[0]

mounted_cache=list((base/'semio-s-artifact-draw-drawing-scene-mounted').glob('*/out/*.rmeta'))
assert len(mounted_cache)==1
cached_symbols=subprocess.run(rust+['-Zls=all',str(mounted_cache[0])],capture_output=True,text=True,check=True).stdout
for key, identifier in re.findall(r'^\d+ (\w+)-([0-9a-f]+) hash ',cached_symbols,re.M):
    dep=base/key.replace('_','-')/identifier/'out'/f'lib{key}-{identifier}.rmeta'
    if dep.exists():known.setdefault(key,dep)
known["serde"] = base / "serde/a902e48b691d4d54/out/libserde-a902e48b691d4d54.rmeta"
known["serde_json"] = base / "serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rmeta"
known["semio_framework_value_native_owned"] = base / "semio-framework-value-native-owned/60f3ce116c20ef50/out/libsemio_framework_value_native_owned-60f3ce116c20ef50.rmeta"
reuse=g/"ap"
expected={"semio_s_artifact_draw_drawing_scene":"d2d17996d99b9c1e76756e966ace3f591a8c10ef486d0ba984172e0823b5ba9c","semio_s_artifact_draw_drawing_scene_paint":"e1371df6c9eec9f9bee5c1e5e45c5244d1536ebbebef10152c71083240943a5b"}
overrides={k:reuse/("lib"+k+".rlib") for k in expected}
for k,v in overrides.items(): assert hashlib.sha256(v.read_bytes()).hexdigest()==expected[k]
search += ["-L","dependency="+str(reuse)]
def check(crate, code, manifest, other=()):
    names=set(dependency_names(manifest))|set(other)
    if crate == "semio_s_artifact_draw_drawing_scene":
        names |= {"semio-framework-trace", "serde_json"}
    if crate.endswith("_paint"):
        names.add("serde")
    if crate.endswith("_mounted"):
        names |= {"semio-framework-value-paged-list","semio-plugin-actor-host","semio-framework-value-native-owned","semio-framework-async-macros","semio-framework-test-fixtures","serde_json","semio-s-artifact-draw-drawing-editor-tool","semio-s-artifact-draw-drawing-mutations","semio-s-artifact-draw-drawing-structure"}
    args=list(search)
    for name in sorted(names):
        key=name.replace('-','_')
        p=library(key)
        args+=['--extern',f'{key}={p}']
        if p.suffix=='.rmeta' and p.with_suffix('.rlib').exists():args+=['--extern',f'{key}={p.with_suffix(".rlib")}']
    (out/(crate+'.rsp')).write_text('\n'.join(args)+'\n')
    dest=out/('mounted-test' if crate.endswith("_mounted") else f'lib{crate}.rlib')
    cmd=rust+['--edition=2024','--crate-type=lib','--crate-name',crate,'-A','warnings','--emit=link','-C','debuginfo=0',
         '-o',str(dest),'-','@'+str(out/(crate+'.rsp'))]
    if crate.endswith("_mounted"):
        cmd.remove("--crate-type=lib"); cmd.append("--test")
    if crate in ("semio_s_artifact_draw_drawing_scene","semio_s_artifact_draw_drawing_scene_paint"):
        cmd += ["--cfg","feature=\"testkit\""]
    print('checking',crate,flush=True)
    subprocess.run(cmd,input=code,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
    assert dest.is_file() and dest.stat().st_size>0
    if crate.endswith("_mounted"):
        subprocess.run([str(dest),"candidate_assets_","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_VIEWER_SCALE_CASES":str(ticket/"viewer-shared-raster-scale-cases-dec12.json")})
        if archive.name == "draw-scene-bindings-assets-joint-test-dec12.zip":
            for case, count in [("peer_binding_tests", 1), ("mounted_viewer_pair_", 4)]:
                result = subprocess.run([str(dest), case, "--nocapture", "--test-threads=1"], check=True, timeout=120, text=True, capture_output=True, env={**os.environ, "RUST_MIN_STACK":"8388608", "CARGO_MANIFEST_DIR":str(manifest.parent)})
                print(result.stdout, flush=True)
                assert f"{count} passed; 0 failed" in result.stdout, result.stdout
        if archive.name == "draw-artboard-root-cursor-dec12.zip":
            subprocess.run([str(dest),"artboard_","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_VIEWER_SCALE_CASES":str(ticket/"viewer-shared-raster-scale-cases-dec12.json"),"DRAW_ARTBOARD_ROOT_CASES":str(ticket / "artboard-root-cursor-cases.json"),"DRAW_ARTBOARD_SIMPLE_CASES":str(ticket / "artboard-simple-cases.json")})
        if archive.name == "draw-raster-graph-reservation-dec12.zip":
            subprocess.run([str(dest),"mounted_reservation_cancel_retires_each_selected_frontier","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_VIEWER_SCALE_CASES":str(ticket/"viewer-shared-raster-scale-cases-dec12.json")})
    overrides[crate]=dest
    print(crate,hashlib.sha256(dest.read_bytes()).hexdigest(),flush=True)

def absolute_modules(code, directory, staged=None):
    if staged is None:staged={}
    return re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'# [path = "'+str(staged.get(m.group(1),directory/m.group(1)))+'"]',code)

with zipfile.ZipFile(archive) as z:
    parts=scene.relative_to(root).as_posix()
    name='tree/'+parts+'/📋️prepare/🦀️.rs'
    prepare_text=z.read(name).decode()
    prepare_probe=out/'prepare.rs'
    prepare_probe.write_text(absolute_modules(prepare_text,scene/'📋️prepare'))
    staged_scene={'📋️prepare/🦀️.rs':prepare_probe}
    boolean='🔀️booleans/🦀️.rs'
    boolean_entry='tree/'+parts+'/'+boolean
    if boolean_entry in z.namelist():
        boolean_probe=out/'boolean.rs'
        boolean_probe.write_text(absolute_modules(z.read(boolean_entry).decode(),scene/Path(boolean).parent))
        staged_scene[boolean]=boolean_probe
    scene_source=absolute_modules((scene/'🦀️.rs').read_text(),scene,staged_scene)
    mounted=scene/'🧵️mounted'
    private=out/'mounted'
    private.mkdir(exist_ok=True)
    for file in mounted.rglob('*.rs'):
        if '📦️packages' in file.parts:continue
        rel=file.relative_to(mounted)
        candidate='tree/'+parts+'/🧵️mounted/'+rel.as_posix()
        dst=private/rel
        dst.parent.mkdir(parents=True,exist_ok=True)
        dst.write_bytes(z.read(candidate) if candidate in z.namelist() else file.read_bytes())
    for name in z.namelist():
        prefix='tree/'+parts+'/🧵️mounted/'
        if not name.startswith(prefix):continue
        dst=private/name[len(prefix):]
        dst.parent.mkdir(parents=True,exist_ok=True)
        dst.write_bytes(z.read(name))
    assets = private / "🖼️candidate-assets/🦀️.rs"
    code = assets.read_text()
    fixture = scene / "🖼️asset/🧪️tests/🔣️.json"
    code = code.replace('include_str!("../../🖼️asset/🧪️tests/🔣️.json")', 'include_str!("' + str(fixture) + '")')
    assets.write_text(code)
    session = private / "📥️raster-session.rs"
    instrumented = session.read_text()
    marker = " fn validate(&self,cx:&StepContext<'_>)"
    assert instrumented.count(marker) == 1
    session.write_text(instrumented.replace(marker, " #[cfg(test)] pub(crate) fn test_detail(&self)->String{format!(\"phase={} selector={}\",self.phase,self.selector.as_ref().zip(self.read.as_ref()).map(|(s,r)|s.test_detail(r.get())).unwrap_or_default())}\n" + marker))
    selector = private / "🖼️visible-raster-roots.rs"
    body = selector.read_text()
    marker = "impl VisibleRasterRoots {"
    assert body.count(marker) == 1
    selector.write_text(body.replace(marker, marker + "\n #[cfg(test)] pub(crate) fn test_detail(&self,doc:&DrawingSnapshot)->String{format!(\"compiled={} scratch={} closing={} compiler={}\",self.compiled,self.scratch.is_some(),self.scratch_close.is_some(),self.scratch.as_ref().map(|s|self.compiler.test_detail(s,doc)).unwrap_or_default())}"))
    compiler = private / "🧭️raster-scope/🧵️compiler.rs"
    body = compiler.read_text()
    marker = "#[derive(Default)]\nenum Phase {"
    assert body.count(marker) == 1
    body = body.replace(marker, "#[cfg_attr(test, derive(Debug))]\n" + marker)
    marker = "#[derive(Clone, Copy)]\nenum ClearTarget"
    assert body.count(marker) == 1
    body = body.replace(marker, "#[cfg_attr(test, derive(Debug))]\n" + marker)
    marker = "impl ScopeCompiler {"
    assert body.count(marker) == 1
    compiler.write_text(body.replace(marker, marker + "\n #[cfg(test)] pub(super) fn test_detail(&self,scratch:&ScopeScratch,doc:&DrawingSnapshot)->String{format!(\"{:?} {}\",self.phase,self.walk.test_detail(&scratch.shape,doc))}"))
    graph = private / "🧭️raster-scope/🗺️graph.rs"
    body = graph.read_text()
    marker = "impl GraphWalk {"
    assert body.count(marker) == 1
    graph.write_text(body.replace(marker, marker + \
        "\n #[cfg(test)] pub(super) fn test_detail(&self,shape:&GraphShape,doc:&DrawingSnapshot)->String{let (kind,work)=match self.pending.as_ref(){Some(GraphEdit::Insert(_)) if shape.rows.has_reserved_slot()=>(\"insert\",shape.rows.push_reserved_source_work_demand().ok()),Some(GraphEdit::Insert(_))=>(\"reserve\",shape.rows.reserve_one_work_demand().ok()),Some(GraphEdit::Close{ordinal,..})=>(\"close\",shape.rows.get_source_work_demand(*ordinal).ok()),None=>(\"none\",None)};format!(\"pending={} work={:?} reserved={} preorder={}\",kind,work,shape.rows.has_reserved_slot(),self.preorder.test_detail(doc))}"))
    if archive.name == "draw-raster-graph-reservation-dec12.zip":
        data = graph.read_text()
        original = "format!(\"pending={} work={:?} reserved={} preorder={}\",kind,work,shape.rows.has_reserved_slot(),self.preorder.test_detail(doc))"
        revised = "format!(\"header={} selection={} pending={} work={:?} reserved={} preorder={}\",self.reservation.header.is_some(),self.reservation.selection.is_some(),kind,work,shape.rows.has_reserved_slot(),self.preorder.test_detail(doc))"
        assert data.count(original) == 1
        graph.write_text(data.replace(original, revised))
    preorder = private / "🧭️raster-scope/🌳️preorder.rs"
    body = preorder.read_text()
    marker = "impl AuthoredPreorder {"
    assert body.count(marker) == 1
    preorder.write_text(body.replace(marker, marker + \
        "\n #[cfg(test)] pub(crate) fn test_detail(&self,doc:&DrawingSnapshot)->String{let f=self.frames[self.depth];let work=if self.depth==0{slot_work(&doc.layers,f.next).ok().flatten()}else{f.next_work};format!(\"depth={} ordinal={} next={} lookup_work={:?} path_work={}\",self.depth,self.ordinal,f.next,work,f.path_work)}"))
    tests = private / "🧪️tests/🔬️unit/🦀️.rs"
    code = tests.read_text()
    for first, last in [("async fn mounted_vector_geometry_drives_real_source_and_exact_complete_canvas", "#[semio_framework_async_macros::async_test]"), ("async fn mounted_pointer_gestures_borrow_real_cache_and_refuse_rebuilt_scene_before_publication", "fn painted_turn")]:
        start = code.index("#[semio_framework_async_macros::async_test]\n" + first)
        end = code.index(last, start + len("#[semio_framework_async_macros::async_test]\n" + first))
        code = code[:start] + code[end:]
    assert "semio_s_artifact_draw_drawing_editor_tool" not in code
    code += (ticket / "mounted-hydration-close-native-dec12.rs").read_text()
    if archive.name == "draw-raster-graph-reservation-dec12.zip":
        code += (ticket / "mounted-reservation-cancel-native-dec12.rs").read_text()
    if archive.name == "draw-artboard-root-cursor-dec12.zip":
        code += (ticket / "artboard-root-cursor-native-dec12.rs").read_text()
    code += (ticket / "viewer-paired-parent-native-dec12.rs").read_text()
    code += (ticket / "viewer-shared-raster-scale-native-dec12.rs").read_text()
    tests.write_text(code)
    check('semio_s_artifact_draw_drawing_scene_mounted',absolute_modules((private/'🦀️.rs').read_text(),private),
          mounted/'📦️packages/🦀️rust/Cargo.toml')
print('Focused staged mounted lifecycle test passed.')
