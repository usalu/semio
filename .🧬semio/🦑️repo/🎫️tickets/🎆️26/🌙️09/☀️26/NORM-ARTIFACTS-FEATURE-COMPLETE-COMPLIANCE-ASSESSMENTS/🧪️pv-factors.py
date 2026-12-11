"""☀️ Compile the production PV draft renderer and parser and compare both with the neutral fixture."""
import json
import pathlib
import subprocess
import sqlite3

root = pathlib.Path.cwd()
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any"
source = (base / "✏️editor/🎮️commands/✏️set-field/🦀️.rs").read_text()
constants = source[source.index("const LABELS_EN:"):source.index("pub fn pv_draft(")]
functions = source[source.index("pub fn pv_draft("):source.index("//#endregion 🔖️Payload")]
interfaces = """
mod semio_ui_locale { pub enum Locale { En, De } }
mod semio_s_artifact_norm_din18599_model {
    pub struct PvMonthlyEvidence {
        pub mean_peak_power_kw: f64,
        pub performance_factor: f64,
        pub plane_irradiation_kwh_m2: [f64; 12],
    }
}
"""
entry = """
fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    if let Some(locale) = std::env::args().nth(1) {
        use semio_s_artifact_norm_din18599_model::PvMonthlyEvidence;
        use semio_ui_locale::Locale;
        let values = input.split_whitespace().map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>();
        let evidence = PvMonthlyEvidence {
            mean_peak_power_kw: values[0],
            performance_factor: values[1],
            plane_irradiation_kwh_m2: values[2..].try_into().unwrap(),
        };
        let locale = if locale == "DE" { Locale::De } else { Locale::En };
        println!("{}", pv_draft(&Some(evidence), locale));
        return;
    }
    match pv_draft_json(&input) {
        Some(value) => println!("{value}"),
        None => std::process::exit(2),
    }
}
"""
checks = (base / "🧬️schema/💡️inferences/⚖️checks/🦀️.rs").read_text()
helper = checks[checks.index("pub enum PvCrystallineCell"):checks.index("/// ☀️ Monthly PV net electricity")]
climate = (base / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
horizontal = next(line for line in climate.splitlines() if line.startswith("pub const POTSDAM_HORIZONTAL_IRRADIANCE_W_M2:"))
tables = (base / "🧬️schema/💡️inferences/⚖️checks/📜️norm-tables/🦀️.rs").read_text()
days = next(line for line in tables.splitlines() if line.startswith("pub const DIN_V_18599_1_DAYS_PER_MONTH:"))
solar = (base / "🧬️schema/💡️inferences/⚖️checks/☀️potsdam-irradiance/🦀️.rs").read_text()
solar = solar[solar.index("const TILTS_DEG:"):]
energy = checks[checks.index("pub fn potsdam_pv_irradiation_kwh_m2("):]
energy = energy[:energy.index("\n}")+2]
program = interfaces + "mod semio_s_artifact_norm_din18599_checks {\n" + "\n".join((helper, horizontal, days, solar, energy)) + "}\n" + constants + functions + entry
generated = pathlib.Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "pv-parser"
try:
    subprocess.run(["rustc", "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    fixture = json.loads((base / "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json").read_text())
    values = [fixture["meanPeakPowerKw"], fixture["performanceFactor"], *fixture["planeIrradiationKwhM2"]]
    drafts = {}
    for locale in ("EN", "DE"):
        labels = json.loads("[" + constants.split("const LABELS_" + locale + ":")[1].split("= [", 1)[1].split("];", 1)[0] + "]")
        fmt = str if locale == "EN" else lambda value: str(value).replace(".", ",")
        text = "\n".join(f"{label} = {fmt(value)}" for label, value in zip(labels, [*values, ""]))
        drafts[locale] = text
        rendered = subprocess.run([str(binary), locale], input=" ".join(map(str, values)), text=True, capture_output=True, check=True)
        assert rendered.stdout.rstrip("\n") == text
        result = subprocess.run([str(binary)], input=text, text=True, capture_output=True, check=True)
        assert json.loads(result.stdout) == fixture
        assert subprocess.run([str(binary)], input="\n".join(text.splitlines()[:-1]), text=True).returncode == 2
        value = fmt(0.82)
        assert subprocess.run([str(binary)], input=text.replace(value, "-0.1"), text=True).returncode == 2
        custom = subprocess.run([str(binary)], input=text.replace(value, fmt(1.2)), text=True, capture_output=True, check=True)
        assert json.loads(custom.stdout) == {**fixture, "performanceFactor": 1.2}
        assert subprocess.run([str(binary)], input="entfernen" if locale == "DE" else "remove", text=True, capture_output=True, check=True).stdout.strip() == "null"
    cases = json.loads((base / "✏️editor/🎮️commands/✏️set-field/pv-factors.json").read_text())
    for case in cases:
        selection = case["selection"]
        locale = "DE" if selection.startswith("kristallin/") else "EN"
        factor = "0,82" if locale == "DE" else "0.82"
        selected = drafts[locale].replace(factor, selection)
        result = subprocess.run([str(binary)], input=selected, text=True, capture_output=True, check=True)
        assert json.loads(result.stdout) == {**fixture, "performanceFactor": case["factor"]}
    for selection in ("unknown/unventilated", "crystalline", ""):
        assert subprocess.run([str(binary)], input=drafts["EN"].replace("0.82", selection), text=True, capture_output=True).returncode == 2
    peaks = json.loads((base / "✏️editor/🎮️commands/✏️set-field/pv-peak.json").read_text())
    for case in peaks:
        text = drafts["EN"]
        first = text.splitlines()[0]
        edited = text.replace(first, "Mean peak power (kW) = " + case["selection"], 1)
        result = json.loads(subprocess.run([str(binary)], input=edited, text=True, capture_output=True, check=True).stdout)
        assert abs(result["meanPeakPowerKw"] - case["mean"]) < 1e-10
    text = drafts["DE"]
    edited = text.replace(text.splitlines()[0], "Mittlere Peakleistung (kW) = mono/2017/66,5", 1)
    result = json.loads(subprocess.run([str(binary)], input=edited, text=True, capture_output=True, check=True).stdout)
    assert abs(result["meanPeakPowerKw"] - 66.5 * 0.182 * 0.9) < 1e-10
    for selection in ("mono/2017/-1", "mono/0/100", "organic/2017/100"):
        text = drafts["EN"]
        edited = text.replace(text.splitlines()[0], "Mean peak power (kW) = " + selection, 1)
        assert subprocess.run([str(binary)], input=edited, text=True, capture_output=True).returncode == 2
    text = drafts["EN"]
    standard = text.replace(text.splitlines()[0], "Mean peak power (kW) = mono/2017/66", 1)
    for technology in ("cis", "cdte", "hit", "organic", "amorphous triple"):
        mismatch = standard.replace("0.82", technology + "/unventilated")
        assert subprocess.run([str(binary)], input=mismatch, text=True, capture_output=True).returncode == 2
    for factor in ("crystalline/moderately ventilated", "0.82"):
        result = subprocess.run([str(binary)], input=standard.replace("0.82", factor), text=True, capture_output=True, check=True)
        assert abs(json.loads(result.stdout)["meanPeakPowerKw"] - 10.8108) < 1e-10
    sample = (base / "✏️editor/🎮️commands/✏️set-field/pv-potsdam.tsv").read_text().splitlines()[1:]
    with sqlite3.connect(":memory:") as db:
        db.execute("CREATE TABLE months (month INT, days INT, irradiance INT, west30 INT)")
        db.executemany("INSERT INTO months VALUES (?,?,?,?)", [line.split("\t") for line in sample])
        expected = [energy for (energy,) in db.execute("SELECT days * irradiance * 24 / 1000.0 FROM months ORDER BY month")]
        west_expected = [energy for (energy,) in db.execute("SELECT days * (2 * irradiance + west30) * 24 / 3000.0 FROM months ORDER BY month")]
    for locale in ("EN", "DE"):
        lines = drafts[locale].splitlines()
        choices = [*lines[:2], *(line.split("=")[0] + "= " for line in lines[2:14])]
        draft = "\n".join([*choices, lines[14] + ("180/0" if locale == "EN" else "180,0/0")])
        result = json.loads(subprocess.run([str(binary)], input=draft, text=True, capture_output=True, check=True).stdout)
        assert result["planeIrradiationKwhM2"] == expected
        sloped = draft.rsplit("=", 1)[0] + "= 270/10"
        result = json.loads(subprocess.run([str(binary)], input=sloped, text=True, capture_output=True, check=True).stdout)
        assert all(abs(actual - expected) < 1e-12 for actual, expected in zip(result["planeIrradiationKwhM2"], west_expected))
        for invalid in ("180/91", "nan/0", "180/"):
            assert subprocess.run([str(binary)], input=draft.rsplit("=", 1)[0] + "= " + invalid, text=True, capture_output=True).returncode == 2
        assert subprocess.run([str(binary)], input="\n".join([*lines[:3], *choices[3:], draft.splitlines()[-1]]), text=True, capture_output=True).returncode == 2
    print("PASS: production Rust renderer, parser, peak and irradiation helpers; 48 factor and 4 peak selections; horizontal and west-facing Potsdam series in both locales against SQLite")
finally:
    binary.unlink(missing_ok=True)
    try:
        generated.rmdir()
    except OSError:
        pass
