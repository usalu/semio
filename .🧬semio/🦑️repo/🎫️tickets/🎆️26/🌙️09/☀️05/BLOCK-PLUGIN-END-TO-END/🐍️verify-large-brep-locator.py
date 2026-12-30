"""🧪️ Compile the live source cursor and its actual neutral-fixture test against pinned mesh dependencies."""
from pathlib import Path
import json, os, subprocess, tempfile
root=Path.cwd()
build=Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
hub=root/"✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep"
source=(hub/"🦀️.rs").read_text()
fragment=source[source.index("/// 📎️ The glTF extension"):source.index("/// 📥️ Borrows and validates")]
serde=build/"serde_json/762d0aeb02e5f2c1/out/libserde_json-762d0aeb02e5f2c1.rlib"
mesh=build/"semio-framework-mesh-engine/02d8ab9031c78d4a/out/libsemio_framework_mesh_engine-02d8ab9031c78d4a.rlib"
generated=Path(__file__).parent/"🗑️generated"; generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="source-locator-",dir=generated) as temp:
    out=Path(temp); deps=out/"deps";deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link=deps/artifact.name
            if not link.exists():link.symlink_to(artifact)
    code="#\u005bderive(Debug,PartialEq,Eq)\u005d pub enum Refusal { Encoding }\nconst MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;\nmod carrier { pub const MAX_SOURCE_ID_BYTES: usize = 256; }\nconst SOURCE_CARRIER_HEADER_BYTES: usize = 13;\n"+fragment+"\n#[path = "+json.dumps(str(hub/"🧪️tests/source-carrier-locator.rs"),ensure_ascii=False)+"] mod source_carrier_locator_tests;\n"
    binary=out/"source-locator-test"
    args=["rustc","--edition=2021","--test","-", "-L",f"dependency={deps}","--extern",f"serde_json={serde}","--extern",f"serde_json={serde.with_suffix(".rmeta")}","--extern",f"semio_framework_mesh_engine={mesh}","--extern",f"semio_framework_mesh_engine={mesh.with_suffix(".rmeta")}","-o",str(binary)]
    subprocess.run(args,input=code,text=True,check=True)
    subprocess.run([binary,"--nocapture"],check=True)

