"""🧪️ Compile and exercise the production influence packer with an in-memory accessor reader."""

import base64
import json
from pathlib import Path
import struct
import subprocess
import sys
import tomllib

root = Path(sys.argv[1])
body = root / "🚪️io" / "🎬️scene-assembly" / "🧵️body"
fixture = json.loads((body / "skin-influences.json").read_text())
bin_values = fixture["bin"]
source = (body / "🦀️.rs").read_text()
io = (root / "🚪️io" / "🦀️.rs").read_text()

def section(text, start, end):
    return text[text.index(start):text.index(end, text.index(start))]

def packed(values, code):
    return base64.b64encode(struct.pack(f"<{len(values)}{code}", *values)).decode()

def shape(record, views):
    variants = {5121: "UnsignedByte", 5123: "UnsignedShort", 5126: "Float"}
    view = views[record["bufferView"]]
    return (
        "Accessor { kind: GltfAccessorType::" + record["type"].title()
        + f', count: {record["count"]}, offset: {view["byteOffset"]}'
        + f', normalized: {str(record.get("normalized", False)).lower()}'
        + ", component_type: GltfComponentType::" + variants[record["componentType"]] + " }"
    )

data = fixture["document"]
description = ",".join(shape(record, data["bufferViews"]) for record in data["accessors"])
attributes = data["meshes"][0]["primitives"][0]["attributes"]
primitive = ",".join(f'("{name}".into(), {value})' for name, value in reversed(attributes.items()))
fixture_bytes = ",".join(map(str, bin_values))
quantized = fixture["normalized"]
quantized_values = quantized["weights"]
quantized_expected = fixture["expected"]["weights"][:]
stride = len(quantized_expected) // 2
quantized_expected[0:4] = [value / 255 for value in quantized_values[0:4]]
quantized_expected[stride:stride + 4] = [value / 255 for value in quantized_values[4:8]]
quantized_bytes = ",".join(map(str, quantized_values))

parts = [r"""
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GltfAccessorType { Vec3, Vec4 }
#[derive(Clone, Copy)]
enum GltfComponentType { UnsignedShort, UnsignedByte, Float }
struct Accessor { kind: GltfAccessorType, count: usize, offset: usize, normalized: bool, component_type: GltfComponentType }
struct Document { accessors: Vec<Accessor> }
struct GltfPrimitive { attributes: Vec<(String, usize)> }
struct GltfReadContext<'a>(&'a Document);
impl GltfReadContext<'_> {
    fn document(&self) -> &Document { self.0 }
}
struct Decoded { components: Vec<f64> }
fn decode_accessor_with(reader: &GltfReadContext<'_>, buffers: &[Vec<u8>], index: usize) -> Result<Decoded, ()> {
    let a = &reader.document().accessors[index];
    let components = (0..a.count * 4).map(|slot| {
        let bytes = &buffers[0][a.offset..];
        match a.component_type {
            GltfComponentType::UnsignedByte => Ok(f64::from(bytes[slot]) / if a.normalized { 255.0 } else { 1.0 }),
            GltfComponentType::UnsignedShort => Ok(f64::from(u16::from_le_bytes(bytes[slot * 2..slot * 2 + 2].try_into().map_err(|_| ())?)) / if a.normalized { 65535.0 } else { 1.0 }),
            GltfComponentType::Float => Ok(f64::from(f32::from_le_bytes(bytes[slot * 4..slot * 4 + 4].try_into().map_err(|_| ())?))),
        }
    }).collect::<Result<_, _>>()?;
    Ok(Decoded { components })
}
""",
section(io, "const B64_TABLE:", "/// 🔓️"),
section(io, "pub fn append_base64", "/// 💯️"),
section(source, "fn append_words", "pub(super) fn float_base64"),
section(source, "fn append_float_buffer", "#[cfg(test)]"),
section(source, "fn skin_sets", "/// 🕸️"),
f"""
fn main() {{
    let mut document = Document {{ accessors: vec![{description}] }};
    let primitive = GltfPrimitive {{ attributes: vec![{primitive}] }};
    let mut buffers = vec![vec![{fixture_bytes}]];
    let mut original = String::new();
    append_skin(&mut original, &GltfReadContext(&document), &buffers, &primitive, 2).unwrap();
    println!("{{}}", original);
    let at = {quantized["accessor"]};
    document.accessors[at].component_type = GltfComponentType::UnsignedByte;
    document.accessors[at].normalized = true;
    buffers[0][{quantized["offset"]}..][..8].copy_from_slice(&[{quantized_bytes}]);
    let mut quantized = String::new();
    append_skin(&mut quantized, &GltfReadContext(&document), &buffers, &primitive, 2).unwrap();
    println!("{{}}", quantized);
    document.accessors[at].normalized = false;
    assert!(append_skin(&mut String::new(), &GltfReadContext(&document), &buffers, &primitive, 2).is_none());
    let mut duplicate = primitive;
    duplicate.attributes.push(("WEIGHTS_0".into(), at));
    assert!(skin_sets(&duplicate).is_none());
}}
"""]

generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "skin-pack-check"
toolchain = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
location = subprocess.check_output(
    ["repo", "tools", "exec", "--light", "rustup", "--", "which", "--toolchain", toolchain, "rustc"],
    text=True, timeout=30,
)
compiler = next(Path(line.strip()) for line in location.splitlines()
                if Path(line.strip()).name in {"rustc", "rustc.exe"} and Path(line.strip()).is_file())
subprocess.run(
    [str(compiler), "--edition=2024", "-o", str(binary), "-"],
    text=True, input="\n".join(parts), check=True, timeout=30,
)
lines = subprocess.check_output([binary], text=True).splitlines()
original, normalized = [json.loads("{" + line[1:] + "}") for line in lines]
assert original == {"joints": {"u32": packed(fixture["expected"]["joints"], "I")}, "weights": {"f32": packed(fixture["expected"]["weights"], "f")}}
assert normalized == {"joints": original["joints"], "weights": {"f32": packed(quantized_expected, "f")}}
print("Compiled influence packer matches the independent floating and normalized byte reference.")
