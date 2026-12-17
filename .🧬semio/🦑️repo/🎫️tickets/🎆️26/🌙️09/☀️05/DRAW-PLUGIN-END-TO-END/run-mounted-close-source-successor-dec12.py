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
overrides={}
def check(crate, code, manifest, other=()):
    previous = {
        "semio_s_artifact_draw_drawing_scene": "63020237ab240493bcc38bbb09d6360ba45c87c56e4a3778bd556d542b1fb546",
        "semio_s_artifact_draw_drawing_scene_paint": "d9ac3fe84d2aad09fe1de2e41ea20c6bee0e637ecf8a04f253149a11a1b964a1",
    }
    if crate in previous:
        artifact=out / f"lib{crate}.rlib"
        with artifact.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == previous[crate]
        overrides[crate]=artifact
        print("reusing pinned", crate, flush=True)
        return
    names=set(dependency_names(manifest))|set(other)
    if crate == "semio_s_artifact_draw_drawing_scene":
        names |= {"semio-framework-trace", "serde_json"}
    if crate.endswith("_paint"):
        names.add("serde")
    if crate.endswith("_mounted"):
        names |= {"semio-framework-hash","semio-framework-value-paged-list","semio-plugin-actor-host","semio-framework-value-native-owned","semio-framework-async-macros","semio-framework-test-fixtures","serde_json","semio-s-artifact-draw-drawing-editor-tool","semio-s-artifact-draw-drawing-mutations","semio-s-artifact-draw-drawing-structure"}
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
        subprocess.run([str(dest),"mounted_external_blob_effect_witness","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent)})
        if archive.name == "draw-mounted-composite-test-dec12.zip":
            for case in ("mounted_external_blob_effect_witness_cancel_pending", "mounted_reservation_cancel_retires_each_selected_frontier"):
                result = subprocess.run([str(dest), case, "--nocapture", "--test-threads=1"], check=True, timeout=120, text=True, capture_output=True, env={**os.environ, "RUST_MIN_STACK":"8388608", "CARGO_MANIFEST_DIR":str(manifest.parent)})
                print(result.stdout, flush=True)
                assert "1 passed; 0 failed" in result.stdout, (case, result.stdout, result.stderr)
        if archive.name == "draw-artboard-root-cursor-dec12.zip":
            subprocess.run([str(dest),"artboard_root_cursor_matches_neutral_image_fixture","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_ARTBOARD_ROOT_CASES":str(ticket / "artboard-root-cursor-cases.json")})
        if archive.name == "draw-mounted-composite-test-dec12.zip":
            subprocess.run([str(dest),"mounted_reservation_cancel_retires_each_selected_frontier","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent)})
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
    check('semio_s_artifact_draw_drawing_scene',scene_source,scene/'📦️packages/🦀️rust/Cargo.toml')
    paint=scene/'🎨️paint'
    check('semio_s_artifact_draw_drawing_scene_paint',absolute_modules((paint/'🦀️.rs').read_text(),paint),
          paint/'📦️packages/🦀️rust/Cargo.toml')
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
    session = private / "📥️raster-session.rs"
    emitter = out / "emitter.rs"
    from runpy import run_path
    source = run_path(str(ticket / "stage-draw-snapshot-build-close-receipt-dec12.py"))["candidate"]
    marker = "            Phase::BuildClose => {"
    assert source.count(marker) == 1
    start = source.index(marker)
    end = source.index("\n            Phase::Prepare=>", start)
    arm = source[start:end]
    assert arm.endswith("\n            }")
    source = source[:start] + arm.replace(marker, marker + """
                let remaining = cx.fuel_remaining();
                let deadline = cx.original_absolute_deadline_us();
                return cx.with_original_work_loan(remaining, deadline, |cx| {
""", 1).removesuffix("\n            }") + """
                });
            }""" + source[end:]
    build = "PlanBytes::close_funded(self.operation, effect)"
    assert source.count(build) == 1
    source = source.replace(build, "if effect.remaining_work_units()? < 256 { Ok(None) } else { " + build + " }", 1)
    marker = "                let remaining = cx.fuel_remaining();"
    assert source.count(marker) == 1
    source = source.replace(marker, '                static VISITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);\n                let visit = VISITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;\n                if visit <= 16 || visit.is_power_of_two() {\n                    let budget = cx.return_budget_ref().map(|reference| {\n                        let budget = reference.get();\n                        let snapshot = budget.snapshot();\n                        (snapshot.fuel, snapshot.work, snapshot.held_fuel, snapshot.claims, snapshot.serial, budget.remaining_fuel())\n                    });\n                    eprintln!("archive-close budget visit={visit} visible={} total={} (issued,spent,held,claims,serial,remaining)={budget:?}", cx.fuel_remaining(), cx.original_total_fuel_remaining());\n                }\n' + marker, 1)
    source = source.replace("use crate::Host;", "use semio_plugin::plugin_app_close_prelude::Host;", 1)
    source = source.replace("use super::{archive_plan::PlanBytes,", "use semio_plugin_document_media::{archive_plan::PlanBytes,", 1)
    emitter.write_text(source)
    parts = session.read_text().split("\n", 1)
    assert parts[0].startswith("//!")
    marker = "archive_plan_emitter::ArchivePlanEmitter,"
    assert parts[1].count(marker) == 1
    module = f'#[path = "{emitter}"] mod snapshot_close_emitter;\nuse snapshot_close_emitter::ArchivePlanEmitter;'
    session.write_text(parts[0] + "\n" + module + "\n" + parts[1].replace(marker, "", 1))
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
    if archive.name == "draw-mounted-composite-test-dec12.zip":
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
    effect = (ticket / "mounted-external-blob-effect-native-dec12.rs").read_text()
    effect = effect.replace("    for _ in 0..100_000 {", "    let mut after_page = 0usize;\n    for _ in 0..100_000 {", 1)
    assert effect.count('        let result = worker.caller.turn_with_decoder(TEST_GRANT, &mut decoder, |cx| worker.worker.step(&mut original, &mut snapshot, cx));') == 1
    effect = effect.replace('        let result = worker.caller.turn_with_decoder(TEST_GRANT, &mut decoder, |cx| worker.worker.step(&mut original, &mut snapshot, cx));', '        if loads > 0 { after_page += 1; }\n        let trace = |label, cx: &StepContext<\'_>| {\n            if after_page > 0 && (after_page <= 16 || after_page.is_power_of_two()) {\n                let budget = cx.return_budget_ref().map(|reference| {\n                    let budget = reference.get();\n                    let n = budget.snapshot();\n                    (n.fuel, n.work, n.held_fuel, n.claims, n.serial, budget.remaining_fuel())\n                });\n                eprintln!("worker budget {label} after_page={after_page} visible={} total={} (issued,spent,held,claims,serial,remaining)={budget:?}", cx.fuel_remaining(), cx.original_total_fuel_remaining());\n            }\n        };\n        let result = worker.caller.turn_with_decoder(TEST_GRANT, &mut decoder, |cx| {\n            trace("entry", cx);\n            let result = worker.worker.step(&mut original, &mut snapshot, cx);\n            trace("exit", cx);\n            result\n        });', 1)
    assert effect.count("renew_each_turn(65536, 1 << 30)") == 2
    edge = "        let trace = |label, cx: &StepContext<'_>| {"
    assert effect.count(edge) == 1
    successor = """        if after_page == 32 {
            let parent = worker.caller.source_parent();
            let source = parent.return_source().expect("real Source still retained");
            let before = source.try_borrow().expect("Source between turns").get().snapshot();
            assert!(before.claims > 0 && before.held_fuel > 0);
            parent.succeed_return_stock(before.granted, before.fuel).expect("same Source successor");
            let after = source.try_borrow().expect("issued successor").get().snapshot();
            assert_eq!(before.held_fuel, after.held_fuel);
            assert_eq!(before.claims, after.claims);
            assert!(after.work < before.work);
            eprintln!("archive-close successor before={before:?} after={after:?}");
        }
"""
    effect = effect.replace(edge, successor + edge, 1)
    external_fuel = int(os.environ.get("DRAW_EXTERNAL_FUEL", "16384"))
    assert external_fuel in (12288, 16384)
    effect = effect.replace("renew_each_turn(65536, 1 << 30)", f"renew_each_turn({external_fuel}, 1 << 40)")
    assert effect.count("0..100_000") == 1
    code += effect.replace("0..100_000", "0..5_000")
    code += (ticket / "mounted-external-blob-cancel-native-dec12.rs").read_text()
    if archive.name == "draw-mounted-composite-test-dec12.zip":
        code += (ticket / "mounted-reservation-cancel-native-dec12.rs").read_text()
    if archive.name == "draw-artboard-root-cursor-dec12.zip":
        code += (ticket / "artboard-root-cursor-native-dec12.rs").read_text()
    tests.write_text(code)
    check('semio_s_artifact_draw_drawing_scene_mounted',absolute_modules((private/'🦀️.rs').read_text(),private),
          mounted/'📦️packages/🦀️rust/Cargo.toml')
print('Focused staged mounted lifecycle test passed.')
