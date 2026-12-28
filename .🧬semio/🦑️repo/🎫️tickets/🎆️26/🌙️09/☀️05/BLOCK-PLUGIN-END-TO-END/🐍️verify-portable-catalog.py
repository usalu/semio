"""🧳️ Compare the native portable catalog codec with Python ZIP and base64."""

import base64
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import zipfile
import zlib

ticket = Path(__file__).parent
base = ticket / "🐍️verify-zip-member-cursor.py"
fixture_setup, _, _ = base.read_text().partition('class StreamingFile(')
namespace = {}
exec(compile(fixture_setup, str(base), "exec"), namespace)
source = namespace["source"].split("fn main() {", 1)[0]
macros = namespace["macros"]
law = namespace["law"]["portableCatalog"]
rust_build = os.environ.get("SEMIO_PORTABLE_RUST_BUILD")
bundle = Path("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs").resolve()
base64_codec = Path("🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs").resolve()
source += f'#[path = "{bundle}"] mod bundle;\n#[path = "{base64_codec}"] mod base64_codec;\n'

source += "\nfn check_inline_urls() {\n"
for case in json.loads((ticket / "🔣️stored-puzzle-catalog.json").read_bytes()):
    url = json.dumps(case["url"], ensure_ascii=False)
    error = case["jsonError"]
    outcome = f'Err("{error}")' if error else "Ok(())"
    source += f"    assert_eq!(bundle::validate_unattached_url({url}), {outcome});\n"
source += "}\n"

source += """
extern crate self as semio_s_artifact_stdio_zip;
pub use base64_codec::{base64_standard_decode, base64_standard_encode_into};
pub mod schema {
    pub mod snapshot { pub use crate::model::{ZipEntry, ZipEntryMetadata}; }
}
pub mod standards {
    pub mod v2_0 { pub mod subsets { pub mod base { pub mod io {
        pub use crate::inspect::{close_zip_directory, open_zip_directory, plan_zip_entry};
        pub use crate::encode::encode_zip;
        pub use crate::byte_primitives::{crc32, Crc32};
    } } } }
    pub mod v_rfc1950 { pub mod subsets { pub mod any { pub mod io {
        pub use crate::raw::inflate_raw_checked;
        pub fn deflate_raw_deterministic(_: &[u8])->Result<Vec<u8>,String>{unreachable!()}
        pub use deflate_raw_deterministic as deflate_raw_deterministic_high_search;
        pub use deflate_raw_deterministic as deflate_raw_deterministic_compact_high_search;
    } } } }
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct MeasuredAllocator;
static THRESHOLD: AtomicUsize = AtomicUsize::new(usize::MAX);
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: MeasuredAllocator = MeasuredAllocator;

fn record_request(size: usize) {
    if size >= THRESHOLD.load(Ordering::Relaxed) {
        REQUESTS.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_request(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn realloc(&self, allocation: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record_request(size);
        unsafe { System.realloc(allocation, layout, size) }
    }
    unsafe fn dealloc(&self, allocation: *mut u8, layout: Layout) {
        unsafe { System.dealloc(allocation, layout) }
    }
}

fn main() {
    use bundle::{CatalogBundle, PUZZLE3D_MANIFEST_BYTES, inline_meshes, mesh_data_url, reference, take_referenced_mesh};
    check_inline_urls();
    let mut args = std::env::args_os().skip(1);
    let path = args.next().unwrap();
    let input = std::fs::read(path).unwrap();
    let expected = std::fs::read(args.next().unwrap()).unwrap();
    let url = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let output = args.next().unwrap();
    let manifest_ok = args.next().unwrap().into_string().unwrap() == "true";
    let mesh_input = args.map(|arg| arg.into_string().unwrap().parse::<usize>().unwrap()).collect::<Vec<_>>();
    assert_eq!(mesh_data_url(&expected).unwrap(), url);
    let inline = inline_meshes([None, Some(url.as_str()), Some("/mesh/shared.glb"), Some(url.as_str())]).unwrap();
    assert_eq!(inline.keys().copied().collect::<Vec<_>>(), [1, 3]);
    assert!(inline.values().all(|mesh| mesh == &expected));
    let stored = "semio-blob:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef:100b";
    assert_eq!(inline_meshes([Some(stored)]).unwrap_err(), "unavailable-catalog-byte-file");
    let mut calls = 0;
    let resolved = bundle::resolved_meshes([None, Some(stored)], |source, limit| {
        calls += 1;
        assert_eq!(source, stored);
        assert_eq!(limit, bundle::MAX_GLB_BYTES);
        Ok(expected.clone())
    }).unwrap();
    assert_eq!(calls, 1);
    assert_eq!(resolved.get(&1), Some(&expected));
    let resolved_archive = CatalogBundle { catalog: "{}".into(), meshes: resolved }.encode(PUZZLE3D_MANIFEST_BYTES).unwrap();
    assert_eq!(CatalogBundle::decode(&resolved_archive, PUZZLE3D_MANIFEST_BYTES).unwrap().meshes[&1], expected.as_slice());
    assert_eq!(bundle::resolved_meshes([Some(stored)], |_, _| Err("unauthorized-byte-file")).unwrap_err(), "unauthorized-byte-file");
    assert_eq!(bundle::resolved_meshes([Some(stored)], |_, _| Ok(vec![0; 20])).unwrap_err(), "invalid-catalog-glb");
    assert_eq!(bundle::resolved_meshes([Some(stored)], |_, _| Ok(vec![0; bundle::MAX_GLB_BYTES + 1])).unwrap_err(), "catalog-asset-budget-exceeded");
    let decoded = CatalogBundle::decode(&input, PUZZLE3D_MANIFEST_BYTES);
    if mesh_input.is_empty() { assert!(decoded.is_err()); return; }
    let decoded = decoded.unwrap();
    let mut remaining = decoded.meshes.clone();
    let restored = [1, 3].into_iter().zip(mesh_input).try_for_each(|(ordinal, reference_index)| {
        assert!(decoded.catalog.contains(&reference(reference_index)));
        assert_eq!(take_referenced_mesh(ordinal, &reference(reference_index), &mut remaining)?, Some(expected.as_slice()));
        Ok::<(), &'static str>(())
    });
    assert_eq!(restored.is_ok() && remaining.is_empty(), manifest_ok);
    let archive = CatalogBundle {
        catalog: decoded.catalog.to_owned(),
        meshes: decoded.meshes.into_iter().map(|(slot, member)| (slot, member.to_vec())).collect(),
    };
    REQUESTS.store(0, Ordering::Relaxed);
    THRESHOLD.store(expected.len(), Ordering::Relaxed);
    let bytes = archive.encode(PUZZLE3D_MANIFEST_BYTES).unwrap();
    THRESHOLD.store(usize::MAX, Ordering::Relaxed);
    assert_eq!(REQUESTS.load(Ordering::Relaxed), 1, "stored ZIP needs one payload-sized output allocation");
    std::fs::write(output, bytes).unwrap();
}
"""
if rust_build:
    puzzle_reader = Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️catalog-bundles/🦀️.rs").resolve()
    source = source.replace("extern crate self as semio_framework_pack_json;", "extern crate semio_framework_pack_json;")
    source = source.replace("pub trait ToValue {}", "pub use semio_framework_pack_json::ToValue;")
    source = source.replace("pub fn to_json_string<V:ToValue>(_:&V)->String { unreachable!() }", "")
    source += f'#[path = "{puzzle_reader}"] mod puzzle_reader;\n'

    for dimension, directory in [("3d", "🧊️3d"), ("5d", "🖐️5d")]:
        writer = next(Path("✏️s/🔌️plugins/🧱️block/🗿️artifacts", directory).glob("**/🧵️serializers/🗿️artifacts/🧩️puzzle/🦀️.rs")).resolve()
        source += f'#[path = "{writer}"] mod writer{dimension};\n'
    helper = (ticket / "🧪️stored-puzzle-projections.rs").resolve()
    source += f'include!("{helper}");\n'

    parser = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs").read_text()
    parser_start = parser.index("pub fn parse_byte_file_url")
    parser_end = parser.index("\n}\n", parser_start) + 2
    source += parser[parser_start:parser_end] + r"""
extern crate self as semio_s_plugin_block_exchange;
pub struct ByteReference { root: [u8; 32], byte_size: u64 }
const BYTE_FILE_URL_SCHEME: &str = "semio-blob:";
const BYTE_FILE_MAXIMUM_BYTES: u64 = 1 << 30;
fn parse_address_text(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    Some([0; 32])
}
pub mod mesh_reference {
    pub fn byte_file_length(url: &str) -> Option<u64> { crate::parse_byte_file_url(url).map(|reference| reference.byte_size) }
}
"""

    source = source.replace("    let manifest_ok = ", "    check_stored_projections(&expected, std::path::Path::new(&output));\n    let manifest_ok = ", 1)

    anchor = "    let decoded = CatalogBundle::decode(&input, PUZZLE3D_MANIFEST_BYTES);"
    source = source.replace(anchor, """
    let restored_by_puzzle = puzzle_reader::decode_catalog_bundle(&input);
    assert_eq!(restored_by_puzzle.is_ok(), manifest_ok);
    if let Ok(fragment) = restored_by_puzzle {
        assert_eq!(fragment["objectKinds"][0]["representations"][1]["url"].as_str(), Some(url.as_str()));
        assert_eq!(fragment["objectKinds"][0]["representations"][3]["url"].as_str(), Some(url.as_str()));
        assert_eq!(fragment["objectKinds"][0]["representations"][2]["url"].as_str(), Some("/mesh/🧊️hexagonal-cut-concrete-forest-left.glb"));
    }
""" + anchor)

baseline_encode = os.environ.get("SEMIO_PORTABLE_ZIP_BASELINE")
if baseline_encode:
    source += f'#[path = "{Path(baseline_encode).resolve()}"] mod baseline_encoder;\n'
    position = "    REQUESTS.store(0, Ordering::Relaxed);"
    source = source.replace(position, """
    let mut baseline = ZipSnapshot::default();
    let metadata = ZipEntryMetadata { compression_method: 0, ..Default::default() };
    baseline.entries.push(ZipEntry { name: "catalog.json".into(), data: archive.catalog.as_bytes().to_vec(), metadata: metadata.clone() });
    baseline.entries.extend(archive.meshes.iter().map(|(slot, member)| ZipEntry {
        name: format!("meshes/{slot}.glb"), data: member.clone(), metadata: metadata.clone(),
    }));
    let old_wire = baseline_encoder::encode_zip(&baseline).unwrap();
""" + position, 1)
    source = source.replace("    std::fs::write(output, bytes).unwrap();", """
    assert_eq!(bytes, old_wire);
    std::fs::write(output, bytes).unwrap();
""", 1)


    mixed_body = b"Catalog ZIP method and descriptor witness\n" * 2048
    compressed = zlib.compress(mixed_body)[2:-4]
    stub = "pub fn deflate_raw_deterministic(_: &[u8])->Result<Vec<u8>,String>{unreachable!()}"
    control = (
        "pub fn deflate_raw_deterministic(data: &[u8])->Result<Vec<u8>,String>{"
        f"assert_eq!(data, {list(mixed_body.splitlines(keepends=True)[0])!r}.repeat(2048));"
        f"Ok(vec!{list(compressed)!r})" + "}"
    )
    assert stub in source
    source = source.replace(stub, control)
    source += """
fn compare_mixed_archive(output: std::ffi::OsString) {
    let stored = ZipEntry {
        name: "notes/é.txt".into(),
        data: b"stored".to_vec(),
        metadata: ZipEntryMetadata { compression_method: 0, ..Default::default() },
    };
    let mut deflated = ZipEntry {
        name: "mesh.bin".into(),
        data: b"Catalog ZIP method and descriptor witness\\n".repeat(2048),
        metadata: ZipEntryMetadata::default(),
    };
    deflated.metadata.local.flags |= 8;
    deflated.metadata.central.flags |= 8;
    deflated.metadata.data_descriptor_signature = true;
    deflated.metadata.central.comment = "mesh attachment".into();
    let mut archive = ZipSnapshot::default();
    archive.comment = "catalog fixture".into();
    archive.entries.extend([stored, deflated]);
    let bytes = encode_zip(&archive).unwrap();
    assert_eq!(bytes, baseline_encoder::encode_zip(&archive).unwrap());
    std::fs::write(output, bytes).unwrap();
}
"""
    source = source.replace("    let input = std::fs::read(path).unwrap();", """
    if path == "--mixed" {
        compare_mixed_archive(args.next().unwrap());
        return;
    }
    let input = std::fs::read(path).unwrap();
""", 1)

constants_start = source.index("pub mod standards")
constants_end = source.index("struct TunedDeflateEncodeJob", constants_start)
source = source[:constants_start] + source[constants_end:]

points = law["mesh"]["vertices"]
positions = struct.pack("<9f", *points)
header = json.dumps({
    "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
    "nodes": [{"mesh": 0}], "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [min(points[i::3]) for i in range(3)], "max": [max(points[i::3]) for i in range(3)]}],
    "bufferViews": [{"buffer": 0, "byteLength": len(positions), "target": 34962}], "buffers": [{"byteLength": len(positions)}],
    "extras": {"padding": "x" * law["mesh"]["paddingBytes"]},
}, separators=(",", ":")).encode()
header += b" " * (-len(header) % 4)
mesh = struct.pack("<4sIII4s", b"glTF", 2, 28 + len(header) + len(positions), len(header), b"JSON")
mesh += header + struct.pack("<I4s", len(positions), b"BIN\0") + positions
glb_prefix = "data:model/gltf-binary;base64,"
mesh_url = glb_prefix + base64.b64encode(mesh).decode()
assert law["manifestLimit"] < len(mesh_url)
assert len(mesh) <= law["meshLimit"]

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
windows = sys.platform == "win32"
extension = ".dll" if windows else ".dylib" if sys.platform == "darwin" else ".so"
prefix = "" if windows else "lib"
with tempfile.TemporaryDirectory(dir=generated) as output:
    directory = Path(output)
    shim = directory / f"{prefix}zip_derives{extension}"
    binary = directory / ("catalog.exe" if windows else "catalog")
    (directory / "macros.rs").write_text(macros, encoding="utf-8")
    (directory / "catalog.rs").write_text(source, encoding="utf-8")
    rustc = ["rustc", "--edition=2024"]
    subprocess.run([*rustc, "--crate-name", "zip_derives", "--crate-type=proc-macro", str(directory / "macros.rs"), "-o", str(shim)], check=True)
    deps = [arg for alias in ("value_derive", "framework_schema", "semio_framework_dsl_record_derive") for arg in ("--extern", f"{alias}={shim}")]
    if rust_build:
        libraries = directory / "rust"
        libraries.mkdir()
        build = Path(rust_build)
        pack = sorted((build / "semio-framework-pack-json").glob("*/*/libsemio_framework_pack_json-*.rlib"))
        pack = [artifact for artifact in pack if artifact.with_suffix(".rmeta").is_file()]
        assert pack, build
        for artifact in build.glob("*/*/out/*"):
            if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
                link = libraries / artifact.name
                if not link.exists():
                    link.symlink_to(artifact)
        deps.extend(["-L", f"dependency={libraries}", "--extern", f"semio_framework_pack_json={pack[-1]}", "--extern", f"semio_framework_pack_json={pack[-1].with_suffix('.rmeta')}"])
        replication = sorted((build / "semio-framework-replication-mutation").glob("*/*/libsemio_framework_replication_mutation-*.rlib"))
        replication = [artifact for artifact in replication if artifact.with_suffix(".rmeta").is_file()]
        assert replication, build
        deps.extend(["--extern", f"semio_framework_replication_mutation={replication[-1]}", "--extern", f"semio_framework_replication_mutation={replication[-1].with_suffix('.rmeta')}"])

    subprocess.run([*rustc, *deps, str(directory / "catalog.rs"), "-o", str(binary)], check=True)
    glb = directory / "mesh.glb"
    glb.write_bytes(mesh)
    url = directory / "mesh.url"
    url.write_text(mesh_url, encoding="utf-8")
    names = lambda indices: [f"meshes/{index}.glb" for index in indices]
    for case in law["cases"]:
        original = directory / "oracle.zip"
        roundtrip = directory / "native.zip"
        refs = names(case["manifestOrdinals"])
        catalog = {"schema": "manifest", "objectKinds": [{"representations": [
            {"url": ""}, {"url": f"semio-catalog:{refs[0]}"}, {"url": law["portableUrl"]}, {"url": f"semio-catalog:{refs[1]}"},
        ]}]}
        manifest = json.dumps(catalog, separators=(",", ":"), ensure_ascii=False).encode()
        entries = names(case["members"])
        with zipfile.ZipFile(original, "w", compression=zipfile.ZIP_STORED) as archive:
            archive.writestr("catalog.json", manifest)
            for name in entries:
                archive.writestr(name, mesh)
        assert original.stat().st_size <= law["archiveLimit"]
        subprocess.run([binary, original, glb, url, roundtrip, str(case["accepted"]).lower(), *map(str, case["manifestOrdinals"])], check=True)
        assert roundtrip.stat().st_size == 22 + sum(76 + 2 * len(name.encode()) + length for name, length in [("catalog.json", len(manifest)), *((name, len(mesh)) for name in entries)])
        with zipfile.ZipFile(roundtrip) as archive:
            assert archive.namelist() == ["catalog.json", *entries]
            assert archive.testzip() is None
            assert archive.read("catalog.json") == manifest
            assert all(archive.read(name) == mesh for name in entries)
            assert all(info.compress_type == zipfile.ZIP_STORED for info in archive.infolist())
        print(f'{case["name"]}: membership decision, ZIP order, CRC and exact GLB verified')
    malformed = (
        [("meshes/1.glb", mesh), ("catalog.json", manifest)],
        [("catalog.json", manifest), ("meshes/3.glb", mesh), ("meshes/1.glb", mesh)],
        [("catalog.json", manifest), ("meshes/1.glb", mesh[:-1])],
    )
    for members in malformed:
        with zipfile.ZipFile(original, "w", compression=zipfile.ZIP_STORED) as archive:
            for name, payload in members:
                archive.writestr(name, payload)
        subprocess.run([binary, original, glb, url, roundtrip, "false"], check=True)
    if rust_build:
        print("The actual Puzzle3D reader and JSON parser agreed with the independent oracle")

        for dimension in ("3d", "5d"):
            with zipfile.ZipFile(roundtrip.with_suffix(f".producer{dimension}.zip")) as archive:
                assert archive.namelist() == ["catalog.json", "meshes/1.glb"]
                assert archive.testzip() is None
                assert archive.read("meshes/1.glb") == mesh
                payload = archive.read("catalog.json")
                manifest = json.loads(payload)
                rows = manifest["objectKinds"][0]["representations"] if dimension == "3d" else manifest["representations"]
                assert rows[1]["url"] == "semio-catalog:meshes/1.glb"
                assert rows[2]["url"] == "/mesh/shared.glb"
                assert b"semio-blob:" not in payload
        print("Actual Block 3D and 5D serializers produced independently checked portable ZIPs")

        browser = ticket / "🧪️browser-retained-catalog.ts"
        storage_url = subprocess.check_output(["bun", str(browser), "--reference", glb], text=True).strip()
        accepted = directory / "ordered-plan-input.zip"
        with zipfile.ZipFile(accepted, "w", compression=zipfile.ZIP_STORED) as archive:
            archive.writestr("catalog.json", json.dumps({
                "schema": "manifest", "objectKinds": [{"representations": [
                    {"url": ""}, {"url": "semio-catalog:meshes/1.glb"}, {"url": law["portableUrl"]}, {"url": "semio-catalog:meshes/3.glb"},
                ]}],
            }, separators=(",", ":"), ensure_ascii=False))
            archive.writestr("meshes/1.glb", mesh)
            archive.writestr("meshes/3.glb", mesh)
        subprocess.run([binary, accepted, glb, url, roundtrip, "true", "1", "3"], env={**os.environ, "SEMIO_TEST_STORAGE_URL": storage_url}, check=True)
        browser_plan = roundtrip.with_suffix(".browser-plan.json")
        assert browser_plan.is_file()
        plan = json.loads(browser_plan.read_bytes())
        assert plan["revision"] == "bb" * 32
        assert [entry["reference"] for entry in plan["entries"][1:]] == [storage_url, storage_url]
        browser_zip = directory / "browser-catalog.zip"
        subprocess.run(["bun", str(browser), browser_plan, glb, browser_zip], check=True)
        subprocess.run([binary, browser_zip, glb, url, roundtrip, "true", "1", "3"], check=True)
        with zipfile.ZipFile(browser_zip) as archive:
            assert archive.namelist() == ["catalog.json", "meshes/1.glb", "meshes/3.glb"]
            assert archive.testzip() is None
            assert archive.read("catalog.json") == plan["entries"][0]["text"].encode()
            assert all(archive.read(path) == mesh for path in ["meshes/1.glb", "meshes/3.glb"])
        print("Browser retained ZIP delivery passed the actual Puzzle3D reader and independent Python ZIP oracle")


        leaked = {"schema": "manifest", "objectKinds": [{"representations": [
            {"url": "semio-catalog:meshes/0.glb"}, {"url": "semio-blob:foreign"},
        ]}]}
        with zipfile.ZipFile(original, "w", compression=zipfile.ZIP_STORED) as archive:
            archive.writestr("catalog.json", json.dumps(leaked, separators=(",", ":")))
            archive.writestr("meshes/0.glb", mesh)
        subprocess.run([binary, original, glb, url, roundtrip, "false", "0"], check=True)
        print("The actual Puzzle3D reader refused a ZIP containing a foreign local URL")


    if baseline_encode:
        mixed = directory / "mixed.zip"
        subprocess.run([binary, "--mixed", mixed], check=True)
        with zipfile.ZipFile(mixed) as archive:
            assert archive.comment == b"catalog fixture"
            assert archive.namelist() == ["notes/é.txt", "mesh.bin"]
            assert archive.read("notes/é.txt") == b"stored"
            assert archive.read("mesh.bin") == mixed_body
            deflated = archive.getinfo("mesh.bin")
            assert deflated.compress_type == zipfile.ZIP_DEFLATED
            assert deflated.flag_bits & 8
            assert deflated.comment == b"mesh attachment"
        print("Stored and mixed outputs match the sealed release ZIP writer byte for byte")
    print(f"three malformed ZIPs refused, GLB SHA-256 {hashlib.sha256(mesh).hexdigest()}")
