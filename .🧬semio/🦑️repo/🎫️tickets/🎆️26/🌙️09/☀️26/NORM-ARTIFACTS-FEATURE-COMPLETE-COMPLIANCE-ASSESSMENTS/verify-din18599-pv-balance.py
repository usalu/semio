"""☀️ Compare the production PV balance selector with SQLite arithmetic for neutral vectors."""
import csv
import pathlib
import sqlite3
import subprocess

base = pathlib.Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any")
checks = base / "🧬️schema/💡️inferences/⚖️checks"
tests = base / "🧬️schema/🧪️tests/⚖️compliance"
vectors = (tests / "🧫️fixtures/☀️pv-balance.tsv").resolve()
rustc = pathlib.Path("/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")
generated = pathlib.Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "din18599-pv-balance-witness"


def block(path, prefix):
    text = path.read_text()
    start = text.index(prefix)
    return text[start:text.index("\n}", start) + 2]


fields = "struct PvMonthlyEvidence { mean_peak_power_kw: f64, performance_factor: f64, plane_irradiation_kwh_m2: [f64;12] }"
basis = "#[derive(Debug)]\n" + block(checks / "🧮️balance-model/🦀️.rs", "pub enum PvGenerationBasis")
days = next(line for line in (checks / "📜️norm-tables/🦀️.rs").read_text().splitlines() if line.startswith("pub const DIN_V_18599_1_DAYS_PER_MONTH:"))
factor = block(checks / "🦀️.rs", "pub fn monthly_photovoltaic_yield_kwh(")
selector = block(checks / "🔥️derived-balance/🦀️.rs", "pub(super) fn pv_balance_generation(").replace("pub(super) ", "", 1)
test = block(tests / "🦀️.rs", "fn photovoltaic_balance_sources_match_neutral_vectors()")
test = "\n".join(line for line in test.splitlines() if not line.lstrip().startswith("use "))
test = "#[test]\n" + test.replace("🧫️fixtures/☀️pv-balance.tsv", str(vectors))
program = "\n".join((fields, basis, days, factor, selector, test))
subprocess.run([str(rustc), "--edition", "2024", "--test", "-o", str(binary), "-"], input=program, text=True, check=True)
subprocess.run([str(binary)], check=True)

with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE months (month INTEGER PRIMARY KEY, days INTEGER)")
    db.executemany("INSERT INTO months VALUES (?, ?)", enumerate((31,28,31,30,31,30,31,31,30,31,30,31), 1))
    with vectors.open(newline="") as handle:
        for record in csv.DictReader(handle, delimiter="\t"):
            a, e, h = (float(record[key]) for key in ("area_m2", "efficiency", "horizontal_w_m2"))
            peak, factor, plane = (None if record[key] == "-" else float(record[key]) for key in ("peak_kw", "factor", "module_kwh_m2"))
            rows = db.execute("""
                SELECT CASE
                    WHEN :peak IS NOT NULL AND min(:peak, :factor, :plane) >= 0 THEN :peak * :factor * :plane
                    WHEN :peak IS NULL AND min(:area,:eff,:horizontal) >= 0 THEN :area * :eff * :horizontal * days * 24 / 1000.0
                END
                FROM months ORDER BY month
            """, {"peak": peak, "factor": factor, "plane": plane, "area": a, "eff": e, "horizontal": h}).fetchall()
            values = [value for (value,) in rows if value is not None]
            finite = len(values) == 12 and float("-inf") < sum(values) < float("inf")
            basis = "ModulePlane" if finite and peak is not None else "HorizontalEstimate" if finite and a > 0 else "NoPv" if finite else "Unverified"
            expected = (values[0], values[1], sum(values)) if finite else (0.0, 0.0, 0.0)
            assert basis == record["basis"], record
            assert all(abs(n - float(record[key])) < 1e-9 for n, key in zip(expected, ("january_kwh", "february_kwh", "annual_kwh"))), record
print("SQLite and the exact Rust selector matched the seven shared balance fixtures.")
