import json
import re
import sqlite3
import subprocess
from pathlib import Path

lane = Path(
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
    "🏃️process/🦀️cargo/🛤️native/🛤️lanes"
)
source = (lane / "🦀️.rs").read_text()
fixture = json.loads((lane / "🧪️tests/🧫️fixtures/host-placement-refresh.json").read_text())
generated = Path(__file__).parent / "🗑️generated"


def definition(name):
    pattern = rf"^pub (?:struct|enum) {name}\b[^\n]*|^pub fn {name}\b[\s\S]*?^}}"
    return re.search(pattern, source, re.MULTILINE).group()


cases = []
with sqlite3.connect(":memory:") as database:
    for row in fixture["cases"]:
        samples = []
        publications = row.get("publication", [True] * len(row["freeBytes"]))
        for free, publication, expected in zip(row["freeBytes"], publications, row["verdicts"], strict=True):
            floor = fixture["floorBytes"]
            wanted = fixture["wantedBytes"]
            held = fixture["heldBytes"]
            capacity = fixture["capacityBytes"]
            verdict, = database.execute("""
                WITH sample(wanted, held, capacity, free, floor) AS (VALUES (?, ?, ?, ?, ?))
                SELECT CASE
                    WHEN wanted > capacity OR free + held < wanted + floor THEN 'refuse'
                    WHEN wanted + held > capacity OR free < wanted + floor THEN 'wait'
                    ELSE 'place'
                END FROM sample
                """, (wanted, held, capacity, free, floor)).fetchone()
            assert verdict == expected, row["id"]
            samples.append(f"({free}, {str(publication).lower()}, Verdict::{verdict.title()})")
        cases.append("    check(&[" + ", ".join(samples) + "]);")

test = f"""
fn check(samples: &[(u64, bool, Verdict)]) {{
    let last_floor = std::cell::Cell::new(None);
    for &(free_bytes, published, verdict) in samples {{
        let floor_bytes = {fixture["floorBytes"]};
        let sample = published.then_some(HostDisk {{ free_bytes, floor_bytes }});
        let observed = host_disk_for_placement(&last_floor, sample, || {{
            assert!(!published);
            Some(free_bytes)
        }}).unwrap();
        assert_eq!(observed, HostDisk {{ free_bytes, floor_bytes }});
        assert_eq!(room_verdict({fixture["wantedBytes"]}, {fixture["heldBytes"]}, 0,
            {fixture["capacityBytes"]}, Some(observed.free_bytes), observed.floor_bytes), verdict);
    }}
}}

fn main() {{
{chr(10).join(cases)}
    let last_floor = std::cell::Cell::new(None);
    assert_eq!(host_disk_for_placement(&last_floor, None, || panic!("no floor")), None);
    for floor_bytes in [20, 40] {{
        let published = HostDisk {{ free_bytes: 50, floor_bytes }};
        assert_eq!(host_disk_for_placement(&last_floor, Some(published), || panic!("published")),
            Some(published));
    }}
    assert_eq!(host_disk_for_placement(&last_floor, None, || None),
        Some(HostDisk {{ free_bytes: 0, floor_bytes: 40 }}));
    let provider: &dyn Fn() -> Option<HostDisk> = &|| None;
    let attempt = std::cell::OnceCell::new();
    assert_eq!(*attempt.get_or_init(provider), None);
}}
"""
unit = generated / "host-placement.rs"
executable = generated / "host-placement"
unit.write_text(
    "#[derive(Debug, Copy, Clone, PartialEq, Eq)]\n" + definition("HostDisk")
    + "\n#[derive(Debug, Copy, Clone, PartialEq, Eq)]\n" + definition("Verdict") + "\n"
    + definition("host_disk_for_placement") + "\n" + definition("room_verdict") + test
)
subprocess.run(["rustc", "--edition=2021", "--crate-name", "host_placement", str(unit),
                "-o", str(executable)], check=True)
subprocess.run([str(executable.resolve())], check=True)
observations = sum(len(row["freeBytes"]) for row in fixture["cases"])
print(f"Rust placement and SQLite oracle agreed for {len(cases)} cases, {observations} observations.")
