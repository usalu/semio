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

    target=root/"✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/📤️brep-source/🧭️target/🦀️.rs"
    code="#[path = "+json.dumps(str(target),ensure_ascii=False)+"] mod target;\n"
    binary=out/"scan-test"
    subprocess.run(["rustc","--edition=2021","--test","-","-L",f"dependency={deps}","--extern",f"serde_json={serde}","--extern",f"serde_json={serde.with_suffix('.rmeta')}","-o",str(binary)],input=code,text=True,check=True)
    subprocess.run([binary,"--nocapture"],check=True)

    index={}
    for fingerprint in build.glob("*/*/fingerprint/lib-*.json"):
        stamp=fingerprint.with_suffix("")
        if stamp.is_file():
            try:index[int.from_bytes(bytes.fromhex(stamp.read_text()),"little")]=fingerprint
            except ValueError:pass
    editor=build/"semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
    rows=json.loads(editor.read_text())["deps"]
    def editor_dependency(name):
        fp=index[next(row[3] for row in rows if row[1]==name)];lane=fp.parent.parent
        return next((lane/"out").glob(f"lib{name}-{lane.name}.rlib"))
    exchange=editor_dependency("semio_s_plugin_block_exchange"); base64=editor_dependency("semio_framework_io_base64")
    schema=next((build/"semio-s-artifact-stdio-semio-brep-schema").glob("*/out/*.rlib"))
    framework=editor_dependency("semio_framework"); replication=next((build/"semio-framework-replication-mutation").glob("*/out/*.rlib"))
    editor_source=target.parent.parent/"🦀️.rs"; text=editor_source.read_text()
    probe=text[text.index("enum SourceProbe {"):text.index("fn with_source<") ]
    publication=text[text.index("fn retained_publication("):text.index("fn source_range(")]
    code="""#[derive(Debug,PartialEq,Eq)] pub enum Refusal { Encoding }
const MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;
mod carrier { pub const MAX_SOURCE_ID_BYTES: usize = 1024; }
const SOURCE_CARRIER_HEADER_BYTES: usize = 13;
extern crate self as semio_s_plugin_block_hubs;
pub mod brep { pub use crate::Refusal; pub use semio_s_artifact_stdio_semio_brep_schema::carrier::{encode_source_carrier,Frame,Unit}; }
use semio_s_artifact_stdio_semio_brep_schema::carrier::SourceCarrierHeader;
fn parse_source_header(bytes:&[u8],length:usize)->Result<SourceCarrierHeader,Refusal>{semio_s_artifact_stdio_semio_brep_schema::carrier::parse_source_header(bytes,length).map_err(|_|Refusal::Encoding)}
use semio_s_plugin_block_exchange::{FileBase64,DERIVED_GLB_DATA_URL_PREFIX,PART_URL_BYTES,Publication,file_stem};
use semio_framework::kernel::Effect;
"""+fragment+"\n#[path = "+json.dumps(str(target),ensure_ascii=False)+"] mod target; use target::Source;\n"+publication+probe+"\n#[path = "+json.dumps(str(target.parent.parent/"🧪️probe.rs"),ensure_ascii=False)+"] mod probe_tests;\n"
    binary=out/"probe-test";args=["rustc","--edition=2021","--test","-","-L",f"dependency={deps}"]
    for name,artifact in [("serde_json",serde),("semio_framework_mesh_engine",mesh),("semio_s_plugin_block_exchange",exchange),("semio_framework_io_base64",base64),("semio_s_artifact_stdio_semio_brep_schema",schema),("semio_framework",framework),("semio_framework_replication_mutation",replication)]:
        args += ["--extern",f"{name}={artifact}","--extern",f"{name}={artifact.with_suffix('.rmeta')}"]
    subprocess.run([*args,"-o",str(binary)],input=code,text=True,check=True)
    subprocess.run([binary,"--nocapture"],check=True)

    # The unmounted shared owner, using its current source with only the mounted fields removed.
    block=editor_dependency("semio_s_plugin_block"); plugin=editor_dependency("semio_plugin")
    start=text.index("    pub fn step(\n"); end=text.index("\n#[cfg(test)]\nfn retained_publication",start)
    stepped=text[start:end]
    helpers=text[text.index("fn source_range("):text.index("/// 📣️ Delivers") if "/// 📣️ Delivers" in text else text.index("#[cfg(test)]\n#[path = \"🧪️probe.rs\"]")]
    scoped=code[:code.index(publication)] + \
        "use semio_s_plugin_block::BlockRepresentation; use semio_plugin::Fault; use semio_s_plugin_block_exchange::{publication,language,Language}; use target::{Target,Scan,Resolution}; use semio_s_artifact_stdio_semio_brep_schema::carrier::parse_source_carrier;\n" + \
        "#[derive(Default)] struct BrepExport { scan: Scan, probe: Option<SourceProbe> } impl BrepExport {\n" + stepped + \
        publication + helpers + \
        "\n#[path = " + json.dumps(str(target.parent.parent/"🧪️probe.rs"),ensure_ascii=False) + "] mod probe_tests;\n" + \
        "#[path = " + json.dumps(str(target.parent.parent/"🧪️shared.rs"),ensure_ascii=False) + "] mod shared_tests;\n"
    args2=args.copy()
    for name,artifact in [("semio_s_plugin_block",block),("semio_plugin",plugin)]: args2 += ["--extern",f"{name}={artifact}","--extern",name + "=" + str(artifact.with_suffix(".rmeta"))]
    subprocess.run([*args2,"-o",str(out/"shared-test")],input=scoped,text=True,check=True)
    subprocess.run([out/"shared-test","--nocapture"],check=True)
