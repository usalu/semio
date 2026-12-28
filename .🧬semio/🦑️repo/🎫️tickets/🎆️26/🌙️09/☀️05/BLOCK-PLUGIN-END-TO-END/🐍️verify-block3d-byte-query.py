"""🧪️ Verify the live Block 3D archive query against canonical OS byte references."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

editor = Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app")
source = (editor / "🦀️.rs").read_text()
start = source.index("    fn document_query(")
query = source[start:source.index("    type Snapshot", start)]
start = source.index("#[cfg(test)]\nmod byte_reference_query_tests")
test = source[start:]
test = test[:test.index("    #[test]\n    fn typed_history")] + "}\n"
test = test.replace('"🧪️tests/🔣️byte-references.json"', json.dumps(str((editor / "🧪️tests/🔣️byte-references.json").resolve()), ensure_ascii=False))
support = """
extern crate self as semio_s_plugin_block;
#[derive(Default)]
struct Block3dSnapshot { representations: Vec<BlockRepresentation> }
pub struct BlockRepresentation {
    id: String, name: String, mesh_url: Option<String>,
    tags: Vec<()>, lod: Option<()>, description: String, attributes: Vec<()>,
}
struct Block3dPlayApp;
trait ArtifactEditor {
    fn document_query(snapshot: &Block3dSnapshot, revision: u64, capability: &str,
        payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize>;
}
"""
build = Path(".cache/b/r/m/u/l/pf7885/debug/build").resolve()
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="block3d-archive-query-", dir=generated) as folder:
    work = Path(folder)
    libs = work / "lib"
    libs.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libs / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    args = ["rustc", "--edition=2024", "-Awarnings", "--test", "-O", "-L", f"dependency={libs}"]
    for dependency in ["semio-os-kernel", "serde_json"]:
        rust_name = dependency.replace("-", "_")
        folder, actual_name = ("semio-framework-replication-mutation", "semio_framework_replication_mutation") if dependency == "semio-os-kernel" else (dependency, rust_name)
        candidates = sorted((build / folder).glob(f"*/*/lib{actual_name}-*.rlib"), reverse=True)
        chosen = next(candidate for candidate in candidates if candidate.with_suffix(".rmeta").exists())
        args += ["--extern", f"{rust_name}={chosen}", "--extern", f"{rust_name}={chosen.with_suffix('.rmeta')}"]
    rust = work / "query.rs"
    rust.write_text(support + "impl ArtifactEditor for Block3dPlayApp {\n" + query + "}\n" + test)
    executable = work / "query"
    subprocess.run([*args, rust, "-o", executable], check=True)
    subprocess.run([executable], check=True)
