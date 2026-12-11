from pathlib import Path
import json, sqlite3, subprocess, tempfile

root = Path.cwd()
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
source = (base / "🧬️schema/💡️inferences/⚖️checks/📐️geotechnical-parts/🦀️.rs").read_text()
fixture = json.loads((base / "🧪️tests/🧫️fixtures/📇️catalogue/sliding-cohesion.json").read_text())
start = source.index("pub fn sliding_resistance_with_params(")
opening = source.index("{", start)
level = 1
end = opening + 1
while level:
    level += (source[end] == "{") - (source[end] == "}")
    end += 1
function = source[start:end]
expected = sqlite3.connect(":memory:").execute("select ? / sqrt(3.0)", (fixture["verticalPermanentN"],)).fetchone()[0]
assert abs(expected - fixture["expectedResistanceN"]) < 1e-6
rust = """pub struct AnnexParams { gamma_phi: f64, gamma_r_e: f64, gamma_r_h: f64 }
fn passive_earth_force_n(_: f64, _: f64, _: f64, _: f64, _: f64) -> f64 { 0.0 }
""" + function + """
fn main() {
 let p = AnnexParams { gamma_phi: 1.0, gamma_r_e: 1.0, gamma_r_h: 1.0 };
 println!("{:.12}", sliding_resistance_with_params(30.0, 400000.0, &p, 0.0, 1.0, 18000.0, false));
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
    file = Path(d) / "witness.rs"
    exe = Path(d) / "witness"
    file.write_text(rust)
    subprocess.run(["rustc", "--crate-name", "sliding_witness", str(file), "-o", str(exe)], check=True)
    actual = float(subprocess.check_output([str(exe)], text=True))
    assert abs(actual - expected) < 1e-6, (actual, expected)
    assert fixture["horizontalVariableN"] * 1.5 > actual
    print(f"production drained resistance {actual:.6f} N; SQLite independent 400000/sqrt(3) {expected:.6f} N; 300000 N demand fails")
if not any(generated.iterdir()):
    generated.rmdir()
