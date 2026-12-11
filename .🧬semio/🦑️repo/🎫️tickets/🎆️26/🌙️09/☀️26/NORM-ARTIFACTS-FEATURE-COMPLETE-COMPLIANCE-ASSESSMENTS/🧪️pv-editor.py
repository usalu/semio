"""☀️ Compile the unchanged PV draft parser and compare its output with the neutral fixture."""
import json
import pathlib
import subprocess

root = pathlib.Path.cwd()
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any"
source = (base / "✏️editor/🎮️commands/✏️set-field/🦀️.rs").read_text()
constants = source[source.index("const LABELS_EN:"):source.index("pub fn pv_draft(")]
parser = source[source.index("fn pv_draft_json("):source.index("//#endregion 🔖️Payload")]
program = constants + parser + '\nfn main() { use std::io::Read; let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap(); match pv_draft_json(&s) { Some(value) => println!("{value}"), None => std::process::exit(2) } }\n'
generated = pathlib.Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "pv-parser"
try:
    subprocess.run(["repo", "tools", "exec", "rustup", "--", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    fixture = json.loads((base / "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json").read_text())
    values = [fixture["meanPeakPowerKw"], fixture["performanceFactor"], *fixture["planeIrradiationKwhM2"]]
    for locale in ("EN", "DE"):
        labels = json.loads("[" + constants.split("const LABELS_" + locale + ":")[1].split("= [", 1)[1].split("];", 1)[0] + "]")
        text = "\n".join(f"{label} = {value}" for label, value in zip(labels, values))
        result = subprocess.run([str(binary)], input=text, text=True, capture_output=True, check=True)
        assert json.loads(result.stdout) == fixture
        assert subprocess.run([str(binary)], input="\n".join(text.splitlines()[:-1]), text=True).returncode == 2
        assert subprocess.run([str(binary)], input=text.replace("0.82", "-0.1"), text=True).returncode == 2
        custom = subprocess.run([str(binary)], input=text.replace("0.82", "1.2"), text=True, capture_output=True, check=True)
        assert json.loads(custom.stdout) == {**fixture, "performanceFactor": 1.2}
        assert subprocess.run([str(binary)], input="entfernen" if locale == "DE" else "remove", text=True, capture_output=True, check=True).stdout.strip() == "null"
    print("PASS: unchanged Rust parser, English and German neutral fixture, invalid drafts and removal")
finally:
    binary.unlink(missing_ok=True)
    try:
        generated.rmdir()
    except OSError:
        pass
