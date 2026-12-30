from pathlib import Path
import json, math, sqlite3, subprocess, tempfile

root = Path("✏️s/🔌️plugins/🪺️nest")
subset = next(root.glob("*artifacts/*2d/*standards/*1/*subsets/*any"))
scene = next(subset.glob("*scene"))
fixture = json.loads(next(scene.glob("*tests/*fixtures/linear-target-frame.json")).read_text())
engine = next(root.glob("*engine"))
linear = next(next(engine.glob("*linear")).glob("*.rs")).resolve()
foundation = next(next(engine.glob("*foundation")).glob("*.rs")).resolve()
paint = next(scene.glob("*paint/*.rs")).read_text()
fragment = paint[paint.index("        let distance = element.pinned_distance"):paint.index("        let id = super::interaction::linear_id")]
checks = []
with sqlite3.connect(":memory:") as db:
    for row in fixture["elements"]:
        angle = float(row["angle"])
        for variant in ("oldTranslation", "newTranslation"):
            translation = row[variant]
            for source, expected in zip((row["start"], row["end"]), row["expected"]):
                x, y = db.execute("select ? * ? - ? * ? + ?, ? * ? + ? * ? + ?", (math.cos(angle), source[0], math.sin(angle), source[1], row["newTranslation"][0], math.sin(angle), source[0], math.cos(angle), source[1], row["newTranslation"][1])).fetchone()
                assert abs(x-expected[0]) < 1e-9 and abs(y-expected[1]) < 1e-9
            pin = "None" if row["pin"] is None else f"Some({float(row['pin'])})"
            def pt(p): return f"[{float(p[0])}, {float(p[1])}]"
            expected = row["expected"]
            checks.append(f"let element = Source {{ pinned_distance: {pin}, start: {pt(row['start'])}, end: {pt(row['end'])} }}; let placement = Placement {{ distance: {float(row['distance'])}, angle: {angle}, translation: {pt(translation)} }}; let line = render(&draft_curve, &element, &placement); assert!((line[0][0]-{float(expected[0][0])}).abs()<1e-8 && (line[0][1]-{float(expected[0][1])}).abs()<1e-8 && (line[1][0]-{float(expected[1][0])}).abs()<1e-8 && (line[1][1]-{float(expected[1][1])}).abs()<1e-8);")
    
curve = [[p[i] + fixture["delta"][i] for i in range(2)] for p in fixture["curve"]]
points = ",".join(f"Point {{ x: {float(x)}, y: {float(y)} }}" for x,y in curve)
source = f"""#[path = {json.dumps(str(linear), ensure_ascii=False)}] mod linear;
use linear::{{Point,Element,PreparedCurve}}; use semio_s_plugin_nest_foundation::InstanceId;
struct Source {{ pinned_distance: Option<f64>, start: [f64;2], end: [f64;2] }}
struct Placement {{ distance:f64, angle:f64, translation:[f64;2] }}
fn linear_pose_at(curve:&PreparedCurve, source:&Source, distance:f64)->Option<(f64,[f64;2])>{{ let p=curve.placement(Element{{instance:InstanceId::new(0,0),start:Point{{x:source.start[0],y:source.start[1]}},end:Point{{x:source.end[0],y:source.end[1]}}}},distance).ok()?;Some((p.angle,[p.translation.x,p.translation.y])) }}
fn render(draft_curve:&Option<PreparedCurve>,element:&Source,placement:&Placement)->[[f64;2];2]{{let moved_target=true; for _ in 0..1 {{ {fragment} return line; }} panic!() }}
fn main(){{let draft_curve=Some(PreparedCurve::new(vec![{points}]).unwrap()); {chr(32).join(checks)} }}"""
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="curve-frame-", dir=generated) as work:
    work = Path(work)
    lib = work / "libsemio_s_plugin_nest_foundation.rlib"
    subprocess.run([str(rust),"--edition=2021","--crate-type=rlib","--crate-name","semio_s_plugin_nest_foundation",str(foundation),"-o",str(lib)],check=True)
    harness = work / "main.rs"
    harness.write_text(source)
    binary = work / "check"
    subprocess.run([str(rust),"--edition=2021","-Awarnings","--extern",f"semio_s_plugin_nest_foundation={lib}",str(harness),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("Extracted paint pose block and real engine agree with fixture and SQLite for old and reissued frames.")
