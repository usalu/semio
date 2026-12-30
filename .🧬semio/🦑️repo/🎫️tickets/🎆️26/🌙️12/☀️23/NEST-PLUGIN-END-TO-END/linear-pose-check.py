from pathlib import Path
import json
import math
import sqlite3
import subprocess
import tempfile

engine = next(Path("✏️s").glob("*plugins/*nest/*engine"))
linear = next(engine.glob("*linear"))
fixture = json.loads(next(linear.glob("*tests/*fixtures/*pose.json")).read_text())
with sqlite3.connect(":memory:") as db:
    for case in fixture["cases"]:
        i = 0 if case["distance"] < 4 else 1
        a, b = fixture["curve"][i:i + 2]
        offset = 0 if i == 0 else 4
        run = math.hypot(b["x"] - a["x"], b["y"] - a["y"])
        center = db.execute("select ? + (? - ?) * (? - ?) / ?, ? + (? - ?) * (? - ?) / ?", (a["x"], b["x"], a["x"], case["distance"], offset, run, a["y"], b["y"], a["y"], case["distance"], offset, run)).fetchone()
        assert all(abs(v - case["center"][k]) < 1e-10 for v, k in zip(center, ("x", "y")))
        angle = math.atan2(b["y"] - a["y"], b["x"] - a["x"])
        assert abs(angle - case["angle"]) < 1e-10
        source = fixture["element"]
        x = (source["start"]["x"] + source["end"]["x"]) / 2
        y = (source["start"]["y"] + source["end"]["y"]) / 2
        assert abs(center[0] - (math.cos(angle) * x - math.sin(angle) * y) - case["translation"]["x"]) < 1e-10
        assert abs(center[1] - (math.sin(angle) * x + math.cos(angle) * y) - case["translation"]["y"]) < 1e-10

rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="linear-pose-", dir=generated) as work:
    work = Path(work)
    foundation = next(next(engine.glob("*foundation")).glob("*.rs"))
    lib = work / "libsemio_s_plugin_nest_foundation.rlib"
    subprocess.run([str(rust), "--edition=2021", "--crate-type=rlib", "--crate-name", "semio_s_plugin_nest_foundation", str(foundation), "-o", str(lib)], check=True)
    def point(p):
        return f"Point {{ x: {float(p['x'])}, y: {float(p['y'])} }}"
    curve = ", ".join(map(point, fixture["curve"]))
    element = fixture["element"]
    checks = []
    for case in fixture["cases"]:
        checks.append(f"let p = prepared.placement(element, {float(case['distance'])}).unwrap();")
        checks.append(f"let mut n = Nester::with_pins(Problem {{ curve: vec![{curve}], elements: vec![element], gap: 0.0 }}, vec![Pin {{ instance: element.instance, distance: p.distance }}]).unwrap(); assert_eq!(n.advance(), Step::Placed(p));")
        for field in ("center", "translation"):
            for axis in ("x", "y"):
                checks.append(f"assert!((p.{field}.{axis} - {float(case[field][axis])}).abs() < 1e-10);")
        checks.append(f"assert!((p.angle - {float(case['angle'])}).abs() < 1e-10);")
    for distance in fixture["invalidDistances"]:
        checks.append(f"assert_eq!(prepared.placement(element, {float(distance)}), Err(Refusal::Pin));")
    source = next(linear.glob("*.rs")).resolve()
    harness = work / "check.rs"
    harness.write_text(f"#[path = {json.dumps(str(source), ensure_ascii=False)}] mod linear; use linear::*; use semio_s_plugin_nest_foundation::InstanceId; fn main() {{ let prepared = PreparedCurve::new(vec![{curve}]).unwrap(); let element = Element {{ instance: InstanceId::new(0, 0), start: {point(element['start'])}, end: {point(element['end'])} }}; {' '.join(checks)} }}")
    binary = work / "check"
    subprocess.run([str(rust), "--edition=2021", "--extern", f"semio_s_plugin_nest_foundation={lib}", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual Rust prepared pose agrees with the neutral fixture and SQLite geometry oracle.")
