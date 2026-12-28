"""🧪️ Verify real GLB attachment intake without waiting for the whole mesh engine build."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

site = Path("🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/📥️glb-document")
fixture = site / "🧪️tests/🔣️attachment-ranges.json"
source = (site / "🦀️.rs").read_text()
start = source.index("/// 🔎️ Locates an embedded buffer view")
end = source.index("/// 🧵️ Owns the parsed scene", start)
scanner = source[start:end].replace('"🧪️tests/🦀️.rs"', json.dumps(str((site / "🧪️tests/🦀️.rs").resolve()), ensure_ascii=False))
build = Path(".cache/b/r/m/u/l/pf7885/debug/build").resolve()
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="glb-attachment-", dir=generated) as folder:
    work = Path(folder)
    libs = work / "lib"
    libs.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libs / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    args = ["rustc", "--edition=2024", "--test", "-O", "-L", f"dependency={libs}"]
    for dependency in ["semio-framework-pack-json", "serde_json"]:
        rust_name = dependency.replace("-", "_")
        candidates = sorted((build / dependency).glob(f"*/*/lib{rust_name}-*.rlib"), reverse=True)
        chosen = next(candidate for candidate in candidates if candidate.with_suffix(".rmeta").exists())
        args += ["--extern", f"{rust_name}={chosen}", "--extern", f"{rust_name}={chosen.with_suffix('.rmeta')}"]
    rust = work / "attachment.rs"
    rust.write_text("use semio_framework_pack_json as json;\n" + scanner)
    executable = work / "attachment"
    subprocess.run([*args, rust, "-o", executable], check=True)
    subprocess.run([executable], check=True)

oracle = """
import {GLTFLoader} from "three/addons/loaders/GLTFLoader.js";
const law = JSON.parse(await Bun.file(process.argv[1]).text());
const data = {
  asset: {version:"2.0"}, extensionsUsed:[law.name],
  extensions:{[law.name]:{bufferView:0}}, buffers:[{byteLength:law.binaryLength}],
  bufferViews:[{buffer:0, byteLength:law.attachment.length, byteOffset:law.attachmentOffset}]
};
const raw = Buffer.from(JSON.stringify(data));
const metadata = Buffer.alloc(Math.ceil(raw.length/4)*4,32);
raw.copy(metadata);
const file = Buffer.alloc(28+metadata.length+law.binaryLength);
file.write("glTF"); file.writeUInt32LE(2,4); file.writeUInt32LE(file.length,8);
file.writeUInt32LE(metadata.length,12); file.write("JSON",16); metadata.copy(file,20);
const binaryAt = 28+metadata.length;
file.writeUInt32LE(law.binaryLength,binaryAt-8); file.write("BIN",binaryAt-4);
Buffer.from(law.attachment).copy(file,binaryAt+law.attachmentOffset);
const loaded=await new GLTFLoader().parseAsync(Uint8Array.from(file).buffer,"");
const decoded=await loaded.parser.getDependency("bufferView",0);
if(Buffer.compare(Buffer.from(decoded),Buffer.from(law.attachment))) throw new Error("Three.js attachment mismatch");
console.log("Three.js recovered the same attached buffer view");
"""
subprocess.run(["bun", "-e", oracle, str(fixture)], check=True)


hub = Path("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep")
exchange = Path("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🗂️file-base64/🦀️.rs")
export = Path("✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-brep-source/🦀️.rs")
browser = Path("./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END") / "🧪️pages-brep-roundtrip.ts"
mesh_law = Path("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-imported-mesh/🔣️.json")
pack = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot").parent.parent / "🖼️assets/🧊️solid/🎒️.pack.semio"


def section(path, left, right):
    """🔍️ Read an unchanged source region between its owned markers."""
    s = path.read_text()
    start = s.index(left)
    return s[start:s.index(right, start)]


carrier = section(hub / "📦️carrier/🦀️.rs", "const MAGIC:", "#[cfg(test)]")
location = section(hub / "🦀️.rs", "/// 📎️ The glTF extension", "/// 📥️ Borrows and validates")
export_methods = section(export, "fn source_range(", "fn refusal(")
file_base64 = exchange.read_text().split("\n", 1)[1]
build_browser_fixture = section(browser, "function largeGlb(", "const importedGlb")
rust_header = """
use semio_framework_pack_json as json;
extern crate self as semio_framework_mesh_engine;
extern crate self as semio_s_plugin_block_hubs;
pub mod io {
    pub mod binary {
        pub mod glb_document {
            pub use crate::GlbAttachmentLocator;
        }
    }
}
pub mod brep { pub use crate::Refusal; }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal { Encoding, Unit, Frame, SourceId, Unreadable, TooLarge }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Unit { Metre, Millimetre }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Frame { YUp, ZUp }
const MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;
const PART_URL_BYTES: usize = 1_000_000;
const IMPORT_FILE_BYTES: usize = 4 * 1024 * 1024;
const IMPORT_PAYLOAD_BYTES: usize = IMPORT_FILE_BYTES.div_ceil(3) * 4 + 256;
const DERIVED_GLB_DATA_URL_PREFIX: &str = "data:model/gltf-binary;base64,";
use carrier::{parse_source_carrier, parse_source_header, SOURCE_CARRIER_HEADER_BYTES};
use file_base64::FileBase64;
"""
driver = """
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let original = std::fs::read(&args[2]).unwrap();
    assert!(bytes.len() > 8192);
    let url = format!("{DERIVED_GLB_DATA_URL_PREFIX}{}", semio_framework_io_base64::base64_standard_encode(&bytes));
    let input = FileBase64::from_payload(&url).unwrap().unwrap();
    assert_eq!(input.decoded_len().unwrap(), bytes.len());
    for range in [0..0, 1..2, 1..17, 7..14, bytes.len()-1..bytes.len(), bytes.len()..bytes.len()] {
        assert_eq!(input.read_range(range.clone()).unwrap(), &bytes[range]);
    }
    assert!(input.read_range(bytes.len()..bytes.len()+1).is_err());
    let start = url.len() - 4;
    let mut invalid_tail = url.as_bytes().to_vec();
    invalid_tail[start] = b'=';
    let invalid_tail = String::from_utf8(invalid_tail).unwrap();
    assert!(FileBase64::from_payload(&invalid_tail).unwrap().unwrap().decoded_len().is_err());
    assert_eq!(inspect_source(Some(&url)), Ok(Some(())));
    assert_eq!(with_source(Some(&url), |data, source| {
        assert_eq!(source, "ImportedMesh");
        data.to_vec()
    }).unwrap().unwrap(), original);
    let (_, source) = source_range(Some(&url)).unwrap().unwrap();
    let mut damaged = bytes.clone();
    damaged[source.start] = 0;
    let damaged_url = format!("{DERIVED_GLB_DATA_URL_PREFIX}{}", semio_framework_io_base64::base64_standard_encode(damaged));
    assert!(inspect_source(Some(&damaged_url)).is_err());
    let mut unreadable_encoded = url.into_bytes();
    unreadable_encoded[DERIVED_GLB_DATA_URL_PREFIX.len() + (source.start / 3) * 4] = b':';
    let unreadable_encoded = String::from_utf8(unreadable_encoded).unwrap();
    assert!(with_source(Some(&unreadable_encoded), |_, _| ()).is_err());
    println!("Block exact export extracted the native source from a {}-byte imported GLB", bytes.len());
}
"""
browser_fixture = """
import {GLTFLoader} from "three/addons/loaders/GLTFLoader.js";
import {validateBytes} from "gltf-validator";
const [fixturePath, packPath, glbPath, sourcePath] = process.argv.slice(2);
const fixture = JSON.parse(await Bun.file(fixturePath).text());
const native = Buffer.from(await Bun.file(packPath).arrayBuffer());
const id = Buffer.from(fixture.sourceId);
const header = Buffer.alloc(13);
header.write("SBRP"); header.set([1, 2, 2], 4);
header.writeUInt16LE(id.length,7); header.writeUInt32LE(native.length,9);
const source = Buffer.concat([header,id,native]);
const glb = largeGlb(source,fixture);
const report = await validateBytes(glb,{uri:"large.glb"});
if(report.issues.numErrors) throw new Error(JSON.stringify(report.issues.messages));
const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,"");
if(parsed.scene.getObjectsByProperty("isMesh",true).length!==1) throw new Error("Missing mounted mesh");
const attachment = await parsed.parser.getDependency("bufferView",2);
if(Buffer.compare(Buffer.from(attachment),source)) throw new Error("Attached bytes changed");
await Bun.write(glbPath,glb);
await Bun.write(sourcePath,source);
console.log("Khronos and Three.js verified the larger imported mesh");
"""
with TemporaryDirectory(prefix="block-glb-export-", dir=generated) as folder:
    work = Path(folder)
    libs = work / "lib"
    libs.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libs / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    args = ["rustc", "--edition=2024", "-Awarnings", "-O", "-L", f"dependency={libs}"]
    for dependency in ["semio-framework-pack-json", "semio-framework-io-base64"]:
        rust_name = dependency.replace("-", "_")
        candidates = sorted((build / dependency).glob(f"*/*/lib{rust_name}-*.rlib"), reverse=True)
        chosen = next(candidate for candidate in candidates if candidate.with_suffix(".rmeta").exists())
        args += ["--extern", f"{rust_name}={chosen}", "--extern", f"{rust_name}={chosen.with_suffix('.rmeta')}"]
    glb_file, source_file = work / "large.glb", work / "source.sbrep"
    # An on-disk entry keeps Three.js and Khronos package resolution rooted in this repository.
    script = work / "fixture.ts"
    script.write_text(build_browser_fixture + browser_fixture)
    subprocess.run(["bun", script, mesh_law, pack, glb_file, source_file], check=True)
    rust = work / "export.rs"
    rust.write_text(rust_header + scanner + "mod carrier { use super::*;\n" + carrier + "}\n"
                    + "mod file_base64 {\n" + file_base64 + "}\n" + location + export_methods + driver)
    executable = work / "export"
    subprocess.run([*args, rust, "-o", executable], check=True)
    subprocess.run([executable, glb_file, source_file], check=True)
