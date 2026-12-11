"""🧪 Build a fixture harness around the unchanged production roof decision."""
import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (root / "🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📇️catalogue/🦀️.rs").read_text(encoding="utf-8")
function = source[source.index("fn roof_diffusion_case("):source.index("fn drying_reserve_case(")]
cases = json.loads((root / "🧪️tests/🧫️fixtures/💧roof-diffusion/🔣️.json").read_text(encoding="utf-8"))["cases"]
rust = ['''use std::collections::HashMap;
#[derive(Default)] struct CaseValues { texts: HashMap<String, String>, numbers: HashMap<String, f64> }
#[derive(Debug, PartialEq)] enum CheckStatus { Info, UnverifiedBasis }
struct LocalizedCopy;
impl LocalizedCopy { fn new(_: &str, _: &str) -> Self { Self } }
''', function, "fn main() {\n"]
for index, case in enumerate(cases):
    rust.append("{ let mut values = CaseValues::default();\n")
    for key in ("element", "figure", "basis", "route", "water"):
        if key in case:
            rust.append(f"values.texts.insert({json.dumps('diffusion_' + key)}.into(), {json.dumps(case[key])}.into());\n")
    for key in ("layer3", "layer4"):
        if key in case:
            rust.append(f"values.numbers.insert({json.dumps('diffusion_' + key + '_sd')}.into(), {float(case[key])!r});\n")
    rust.append(f"assert_eq!(roof_diffusion_case(&values).0 == CheckStatus::Info, {str(case['expected']).lower()}, \"case {index}\"); }}\n")
rust.append(f'println!("Production Rust: {len(cases)} cases passed"); }}\n')
out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
(out / "roof_diffusion.rs").write_text("".join(rust), encoding="utf-8")
