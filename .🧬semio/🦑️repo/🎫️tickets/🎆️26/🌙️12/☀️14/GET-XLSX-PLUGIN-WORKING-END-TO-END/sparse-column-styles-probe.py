"""🎨 Compile the real inherited-style projector with the shared XML source harness."""
import json
import subprocess
from pathlib import Path
from xml.dom import minidom

here = Path(__file__).parent
scope = {"__file__": str(here / "targeted-protection-probe.py")}
exec((here / "targeted-protection-probe.py").read_text(encoding="utf-8").split("out=here/")[0], scope)
base = scope["base"]
directory = base / "🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style"
fixtures = json.loads((directory / "sparse-column-styles.json").read_text(encoding="utf-8"))
checks = []
for case in fixtures:
    namespace = "http://purl.oclc.org/ooxml/spreadsheetml/main" if case["strict"] else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    definitions = "".join(f'<col min="{low}" max="{high}" style="{style}"/>' for low, high, style in case["definitions"])
    xml = minidom.parseString(f'<worksheet xmlns="{namespace}"><cols>{definitions}</cols></worksheet>')
    node = scope["node"](xml.documentElement)
    expected = ",".join(f"({column}, {style})" for column, style in case["expected"])
    checks.append(f"let root = {node};")
    checks.append(f'let selected = {case["columns"]};')
    checks.append(f'let expected: &[(u32, usize)] = &[{expected}];')
    checks.append("assert_eq!(inherited_style::selected_columns(&root, &selected).into_iter().collect::<Vec<_>>(), expected);")
    checks.append("assert_eq!(inherited_style::columns(&root, 0..16384).into_iter().filter(|(column, _)| selected.contains(&(*column as usize))).collect::<Vec<_>>(), expected);")

rust = "\n".join([
    scope["preamble"],
    scope["helpers"],
    "mod inherited_style { use super::*; use std::ops::Range;",
    scope["style"],
    "}\nfn main() {",
    "\n".join(checks),
    "}",
])
directory = here / "🗑️generated"
directory.mkdir(exist_ok=True)
generated = directory / "sparse-column-styles-probe.rs"
binary = directory / "sparse-column-styles-probe"
generated.write_text(rust, encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, generated], check=True)
subprocess.run([binary], check=True)
print(f"{len(fixtures)} actual selected-column style cases passed")
