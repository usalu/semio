from pathlib import Path
import math, sqlite3, subprocess
root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📐️part2"
source = (base / "🦀️.rs").read_text()
start = source.index("fn port_placement_valid(")
end = source.index("\n}", start) + 2
fixture = (base / "port-placement.tsv").read_text().splitlines()
out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
harness = out / "iso-port-placement.rs"
harness.write_text(source[start:end] + "\nfn main() {\n" + "\n".join("println!(\"{}\", port_placement_valid([%s], [%s]));" % (", ".join("f64::" + x.upper() if x.lower() in ("nan", "inf") else x + (".0" if x.lstrip("-").isdigit() else "") for x in line.split("\t")[1:4]), ", ".join("f64::" + x.upper() if x.lower() in ("nan", "inf") else x + (".0" if x.lstrip("-").isdigit() else "") for x in line.split("\t")[4:7])) for line in fixture) + "\n}\n")
text = harness.read_text().replace("f64::INF", "f64::INFINITY")
harness.write_text(text)
subprocess.run(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc", str(harness), "-o", str(out / "iso-port-placement")], check=True)
actual = subprocess.check_output([str(out / "iso-port-placement")], text=True).splitlines()
connection = sqlite3.connect(":memory:")
for line, found in zip(fixture, actual):
    fields = line.split("\t")
    values = [float(x) for x in fields[1:7]]
    query = "select " + " and ".join("? is not null and abs(?) <= 1.7976931348623157e308" for _ in values) + " and (? != 0 or ? != 0 or ? != 0)"
    oracle = connection.execute(query, [v for x in values for v in (x, x)] + values[3:]).fetchone()[0]
    assert (found == "true") == bool(oracle) == (fields[7] == "true"), (fields[0], found, oracle)
print(f"{len(fixture)} Rust cases agree with SQLite")
