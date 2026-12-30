"""🧪 Compile and run the actual native catalog helper against cached first-party crates."""
import os
import json
import struct
import zipfile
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
    source += r'''
#[test] fn browser_archive() {
    let input = std::fs::read(std::env::var("BROWSER_CATALOG").unwrap()).unwrap();
    let expected = std::fs::read(std::env::var("CATALOG_MESH").unwrap()).unwrap();
    let result = native_portable_catalog::inspect_native_catalog(&input, "manifest", &|| false, &mut |_, _| {}, &mut |bytes, _, _, _| {
        assert_eq!(bytes, expected); Ok(format!("semio-blob:{}:{}b", "a".repeat(64), bytes.len()))
    }).unwrap();
    assert!(result.manifest.contains("-0.0")); assert_eq!(result.assets.len(), 1);
}
'''
    path = work / "catalog.rs"; path.write_text(source)
    binary = work / "catalog"
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", "-L", f"dependency={libs}", *args, str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], env={**os.environ, "BROWSER_CATALOG":str(browser), "CATALOG_MESH":str(mesh_path)}, check=True)
print("Native portable catalog actual helper passed")
