from pathlib import Path
import json
import random
import subprocess
import tempfile

root = Path.cwd()
ticket = Path(__file__).parent
engine = next(root.glob("✏️s/*plugins/*nest/*engine"))
math = next(engine.glob("*solid/*math/*.rs"))
clip = next(engine.glob("*spatial/*subset-sum/*box-intersection.rs"))
generator = random.Random(12063)
cases = [
    dict(
        name=f"seeded orientation {index:03d}",
        part=[generator.uniform(0.1, 3) for _ in range(3)],
        translation=[generator.uniform(-2, 2) for _ in range(3)],
        rotation=[generator.uniform(-1, 1) for _ in range(4)],
        target=[generator.uniform(0.1, 3) for _ in range(3)],
    )
    for index in range(128)
]
calls = "\n".join(
    f'println!("{{:.17e}}", clip({case["part"]}, {case["translation"]}, {case["rotation"]}, {case["target"]}).unwrap());'
    for case in cases
)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="spatial-box-differential-", dir=generated) as work:
    source = Path(work) / "check.rs"
    binary = Path(work) / "check"
    check_cases = Path(work) / "cases.json"
    source.write_text(f"""
#[path = "{math}"] mod math;
#[path = "{clip}"] mod box_intersection;
use box_intersection::box_inside_box_volume as clip;
fn main() {{ {calls} }}
""")
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
    values = subprocess.check_output([str(binary)], text=True).splitlines()
    assert len(values) == len(cases)
    for case, volume in zip(cases, values):
        case["volume"] = float(volume)
    check_cases.write_text(json.dumps({"cases": cases}))
    output = subprocess.check_output(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "spatial-box-hull-oracle.cjs"), str(check_cases)], text=True)
    assert sum(line.startswith("seeded orientation ") for line in output.splitlines()) == len(cases)
print(f"Production box clipping matched the independent Three.js convex-hull oracle for all {len(cases)} seeded poses.")
