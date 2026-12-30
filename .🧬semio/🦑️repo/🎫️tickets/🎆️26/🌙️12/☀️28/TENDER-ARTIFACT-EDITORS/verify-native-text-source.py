"""Check the desktop's actual source selector without building the WGPU host."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save")
declaration = (source / "🧮️declaration.rs").read_text()
selector = declaration[declaration.index("    pub fn natural_source"):declaration.index("    pub fn filename")]
kernel = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🧮️kernel-core/📥️original-media.rs").read_text()
admission = kernel[kernel.index("pub(super) fn natural_declaration_bytes"):kernel.index("fn valid_natural_control")]
cases = json.loads((source / "natural-open.json").read_text())

def option(value):
    return "None" if value is None else f"Some({value})"

rust = r'''
mod semio_framework {
    pub mod kernel {
        pub struct NaturalSourceWireDeclaration { pub format_kind: String, pub media_type: String, pub extension: String, pub binary: bool }
    }
}
struct NativeMediaDeclaration {
    format_kind: String, mime: String, suffix: Option<String>, binary: bool, paged_maximum: Option<u32>,
}
impl NativeMediaDeclaration {
    SELECTOR
}
mod kernel {
    use super::semio_framework::kernel::NaturalSourceWireDeclaration;
    const COMMAND_PAGE_MAXIMUM_BYTES: usize = 65536;
    ADMISSION
}
fn main() {
    for (format, mime, extension, binary, paged_maximum, maximum) in CASES {
        let declaration = NativeMediaDeclaration {
            format_kind: format.into(), mime: mime.into(), suffix: Some(extension.into()), binary, paged_maximum,
        };
        let source = declaration.natural_source();
        assert_eq!(source.as_ref().map(|(_, limit)| *limit), maximum, "{extension}");
        if let Some((source, _)) = source {
            assert_eq!(source.extension, format!(".{extension}"));
            assert_eq!(source.binary, binary);
            assert_eq!(source.format_kind, format);
            assert_eq!(source.media_type, mime);
            assert!(kernel::valid_natural_declaration(&source, 1));
            assert!(!kernel::valid_natural_declaration(&source, 0));
            let mut invalid = source;
            invalid.extension.clear();
            assert!(!kernel::valid_natural_declaration(&invalid, 1));
        }
    }
}
'''
rows = []
for case in cases:
    first = ", ".join(json.dumps(case[key]) for key in ["format", "mime", "extension", "binary"])
    rows.append(f"({first}, {option(case['paged'])}, {option(case['maximum'])})")
harness = generated / "native-source-selector.rs"
binary = generated / "native-source-selector"
harness.write_text(rust.replace("SELECTOR", selector).replace("ADMISSION", admission).replace("CASES", "[" + ",\n".join(rows) + "]"))
subprocess.run([sys.argv[1], "--edition", "2021", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"Desktop native source selector and kernel gate passed {len(cases)} neutral format cases.")
