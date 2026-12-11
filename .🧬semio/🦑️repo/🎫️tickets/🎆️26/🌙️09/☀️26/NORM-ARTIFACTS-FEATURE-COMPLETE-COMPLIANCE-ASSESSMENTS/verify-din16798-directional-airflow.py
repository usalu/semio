"""🌬️ Verify the extracted Part 17 airflow evidence classification with SQLite."""
from pathlib import Path
import sqlite3
import subprocess

source = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/🦀️.rs")
vectors = source.with_name("🔣️airflow.tsv").resolve()
text = source.read_text()
start = text.index("enum RecordedMeasurement")
end = text.index("/// 📚️ Assess the documentary", start)
tests = text[text.index("#[cfg(test)]"):]
rust = text[start:end] + tests.replace("🔣️airflow.tsv", str(vectors)).replace("fan-power.tsv", str(source.with_name("fan-power.tsv").resolve())).replace("filter-findings.tsv", str(source.with_name("filter-findings.tsv").resolve())).replace("🔣️operating-periods.tsv", str(source.with_name("🔣️operating-periods.tsv").resolve()))
out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
binary = out / "din16798-recorded-airflow"
compiler = Path("/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")
subprocess.run([str(compiler), "--edition", "2024", "--test", "-o", str(binary), "-"], input=rust, text=True, check=True)
subprocess.run([str(binary)], check=True)
with sqlite3.connect(":memory:") as db:
    for row in vectors.read_text().splitlines()[1:]:
        case, amount, reference, expected = row.split("\t")
        flow = float(amount) if amount else None
        value, = db.execute("""
            SELECT CASE
                WHEN ?1 IS NULL AND trim(?2) = '' THEN 'absent'
                WHEN ?1 BETWEEN 0 AND 1.7976931348623157e308 AND trim(?2) <> '' THEN 'info'
                ELSE 'unverified'
            END
        """, (flow, reference)).fetchone()
        assert value == expected, case
print("SQLite and the exact Rust report classifier matched all seven evidence fixtures.")
