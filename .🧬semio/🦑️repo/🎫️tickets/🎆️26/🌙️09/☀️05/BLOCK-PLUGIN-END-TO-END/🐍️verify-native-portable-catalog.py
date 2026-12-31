"""🧪 Compile and run the actual native catalog helper against cached first-party crates."""
import os
import json
import struct
import zipfile
import runpy
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

root = Path.cwd()
ticket = Path(__file__).parent
native = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open"
helper = native / "📥️native-portable-catalog.rs"
stored = (native / "📦️native-stored-zip.rs").read_text()
glb = stored[stored.index("pub(super) struct GlbFrame"):stored.index("struct ZipSink")]
source = r'''mod native_stored_zip { FRAME }
mod native_byte_staging {
    pub fn stage_validated_model(_: &[u8], _: u64, _: &dyn Fn()->bool, _: &mut dyn FnMut(u64,u64)) -> Result<String,String> { unreachable!() }
    pub fn stage_validated_stream(_: &mut dyn std::io::Read, _: u64, _: u64, _: &dyn Fn()->bool, _: &mut dyn FnMut(u64,u64)) -> Result<String,String> { unreachable!() }
}
#[path = "HELPER"] mod native_portable_catalog;
'''.replace("FRAME", glb).replace("HELPER", str(helper))
build = Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-catalog-", dir=generated) as work_dir:
    work = Path(work_dir); libs = work / "libs"; libs.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libs / artifact.name
            if not link.exists(): link.symlink_to(artifact)
    args = []
    for name in ["semio-framework-deflate", "semio-framework-pack-json", "semio-framework-replication-mutation"]:
        crate = name.replace("-", "_")
        candidates = sorted((build / name).glob(f"*/*/lib{crate}-*.rlib"))
        artifact = next((p for p in reversed(candidates) if p.with_suffix(".rmeta").is_file()), None)
        assert artifact is not None, name
        args += ["--extern", f"{crate}={artifact}", "--extern", f"{crate}={artifact.with_suffix('.rmeta')}"]
    manifest = '{"schema":"manifest","coordinate":-0.0,"objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}'
    size = 1_440_388
    mesh = b"glTF" + struct.pack("<III", 2, size, size - 20) + b"JSON" + b" " * (size - 20)
    manifest_path = work / "manifest.json"; manifest_path.write_text(manifest)
    mesh_path = work / "mesh.glb"; mesh_path.write_bytes(mesh)
    browser = work / "browser.zip"
    writer = root / "🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts"
    js = "import {readFileSync,writeFileSync} from 'node:fs'; import {writeZip} from " + json.dumps(writer.as_uri()) + "; writeFileSync(process.argv[3],writeZip([{name:'catalog.json',bytes:readFileSync(process.argv[1])},{name:'meshes/1.glb',bytes:readFileSync(process.argv[2])}]));"
    subprocess.run(["node", "--experimental-transform-types", "--input-type=module", "-e", js, str(manifest_path), str(mesh_path), str(browser)], check=True)
    with zipfile.ZipFile(browser) as z:
        assert z.namelist() == ["catalog.json", "meshes/1.glb"] and z.testzip() is None
        assert z.read("catalog.json").decode() == manifest and z.read("meshes/1.glb") == mesh
    corpus = runpy.run_path(str(ticket / "🐍️native-catalog-range-corpus.py"))
    corpus_paths = []
    for row in corpus["fixture"]["cases"]:
        path = work / (row["name"] + ".zip")
        path.write_bytes(corpus["cases"][row["name"]])
        corpus_paths.append(path)
    source += r'''
fn exact_stage(reader: &mut dyn std::io::Read, size:u64, _:u64, cancelled:&dyn Fn()->bool, progress:&mut dyn FnMut(u64,u64)) -> Result<String,String> {
    use semio_framework_replication_mutation::{ByteTreeWriter, address_text};
    let mut writer=ByteTreeWriter::default(); let mut sink=|_: [u8;32], _: Vec<u8>| {}; let mut chunk=[0u8;8192]; let mut done=0;
    while done<size { if cancelled() { return Err("cancelled".into()); } let n=reader.read(&mut chunk).map_err(|e| e.to_string())?; if n==0 { return Err("truncated".into()); } writer.push(&chunk[..n],&mut sink).map_err(|e| format!("{e:?}"))?; done+=n as u64; progress(done,size); }
    let reference=writer.finish(&mut sink).map_err(|e| format!("{e:?}"))?;
    Ok(format!("semio-blob:{}:{}b",address_text(&reference.root),reference.byte_size))
}
#[test] fn independent_python_zip_corpus() {
    let paths = std::env::split_paths(&std::env::var_os("RANGE_CORPUS").unwrap()).collect::<Vec<_>>();
    let expected = [true, true, true, true, false, false, false]; assert_eq!(paths.len(),expected.len());
    for (path, accepted) in paths.iter().zip(expected) {
        let bytes=std::fs::read(path).unwrap();
        let memory=native_portable_catalog::inspect_native_catalog(&bytes,"manifest",&||false,&mut |_,_|{},&mut |data,max,cancelled,progress| exact_stage(&mut std::io::Cursor::new(data),data.len() as u64,max,cancelled,progress));
        let mut reader=std::io::Cursor::new(&bytes);
        let ranged=native_portable_catalog::inspect_native_catalog_reader(&mut reader,bytes.len(),"manifest",&||false,&mut |_,_|{},&mut exact_stage);
        assert_eq!(memory.is_ok(),accepted,"memory: {}",path.display()); assert_eq!(ranged.is_ok(),accepted,"range: {}",path.display());
        if let (Ok(a),Ok(b))=(memory,ranged) { assert_eq!(a.manifest,b.manifest); assert_eq!(a.assets,b.assets); }
    }
}
#[test] fn browser_archive() {
    let input = std::fs::read(std::env::var("BROWSER_CATALOG").unwrap()).unwrap();
    let expected = std::fs::read(std::env::var("CATALOG_MESH").unwrap()).unwrap();
    let result = native_portable_catalog::inspect_native_catalog(&input, "manifest", &|| false, &mut |_, _| {}, &mut |bytes, _, _, _| {
        assert_eq!(bytes, expected); Ok(format!("semio-blob:{}:{}b", "a".repeat(64), bytes.len()))
    }).unwrap();
    assert!(result.manifest.contains("-0.0")); assert_eq!(result.assets.len(), 1);
    let mut source = std::io::Cursor::new(&input);
    let result = native_portable_catalog::inspect_native_catalog_reader(&mut source, input.len(), "manifest", &|| false, &mut |_, _| {}, &mut |reader, size, _, cancelled, progress| {
        use semio_framework_replication_mutation::{ByteTreeWriter, address_text};
        let mut writer=ByteTreeWriter::default(); let mut sink=|_: [u8;32], _: Vec<u8>| {}; let mut chunk=[0u8;8192]; let mut done=0;
        while done<size { if cancelled() { return Err("cancelled".into()); } let n=reader.read(&mut chunk).map_err(|e| e.to_string())?; if n==0 { return Err("truncated".into()); } writer.push(&chunk[..n],&mut sink).map_err(|e| format!("{e:?}"))?; done+=n as u64; progress(done,size); }
        let reference=writer.finish(&mut sink).map_err(|e| format!("{e:?}"))?;
        Ok(format!("semio-blob:{}:{}b",address_text(&reference.root),reference.byte_size))
    }).unwrap();
    assert!(result.manifest.contains("-0.0")); assert_eq!(result.assets.len(), 1);
}
'''
    path = work / "catalog.rs"; path.write_text(source)
    binary = work / "catalog"
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", "-L", f"dependency={libs}", *args, str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], env={**os.environ, "BROWSER_CATALOG":str(browser), "CATALOG_MESH":str(mesh_path), "RANGE_CORPUS":os.pathsep.join(map(str, corpus_paths))}, check=True)
print("Native portable catalog actual helper passed")
