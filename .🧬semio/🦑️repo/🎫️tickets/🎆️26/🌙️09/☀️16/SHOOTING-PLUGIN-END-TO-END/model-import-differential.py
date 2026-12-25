"""⚖️ Feeds the same generated and damaged model files to the Rust and the TypeScript converter and compares what each answers:
the GLB document and binary chunk, or the stated fault. Uses the libraries `model-import-check.py` uses."""
import base64, glob, json, math, os, random, subprocess, sys

TICKET = os.path.dirname(os.path.abspath(__file__))
exec(open(os.path.join(TICKET, "model-import-check.py"), encoding="utf-8").read().split("binary = os.path.join")[0])
main = os.path.join(target, "differential.rs")
with open(main, "w") as handle:
    handle.write('''#[path = "%s"]
mod interchange;
use interchange::{import_model, ModelFault};
fn main() {
    let cases = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for line in cases.lines() {
        let (name, data) = line.split_once('\\t').unwrap();
        match import_model(name, &format!("data:;base64,{data}"), 2 * 1024 * 1024) {
            Ok(model) => println!("glb:{}", model.url.split_once(',').unwrap().1),
            Err(ModelFault::Malformed(Some(line))) => println!("malformed:{line}"),
            Err(ModelFault::External(file)) => println!("external:{file}"),
            Err(fault) => println!("{}", match fault { ModelFault::Malformed(None) => "malformed", ModelFault::Unsupported => "unsupported", ModelFault::Empty => "empty", _ => "too-large" }),
        }
    }
}
''' % SOURCE)
rust = os.path.join(target, "differential")
subprocess.run([RUSTC, "--edition=2024", "-O", "--crate-name", "differential", main, "-o", rust, "-A", "dead_code"] + externs(["semio_framework_mesh_engine", "semio_framework_pack_json", "semio_framework_value", "protocol=replication"]), check=True)

random.seed(int(sys.argv[1]) if len(sys.argv) > 1 else 1)


def polygon():
    count = random.randint(3, 14)
    angles = sorted(random.uniform(0, 2 * math.pi) for _ in range(count))
    points = [(r * math.cos(a), r * math.sin(a)) for a, r in ((a, random.choice([1, 2, 3, random.uniform(0.3, 4)])) for a in angles)]
    if random.random() < 0.5:
        points = [(round(x), round(y)) for x, y in points]
    if random.random() < 0.4:
        at = random.randrange(count)
        a, b = points[at], points[(at + 1) % count]
        points.insert(at + 1, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2))
    if random.random() < 0.15:
        random.shuffle(points)
    u, v = random.choice([((1, 0, 0), (0, 1, 0)), ((0, 1, 0), (0, 0, 1)), ((1, 0, 1), (0, 1, 0)), ((1, 1, 0), (0, 1, -1)), ((0, 0, 1), (1, 0, 0))])
    if random.random() < 0.5:
        points.reverse()
    return [tuple(x * u[i] + y * v[i] for i in range(3)) for x, y in points]


cases = []
for _ in range(1500):
    face = polygon()
    text = "".join("v %r %r %r\n" % point for point in face) + "vn 0 0 3\nusemtl m\nf " + " ".join(str(i + 1) + ("//1" if i % 2 else "") for i in range(len(face))) + "\n"
    cases.append(("face.obj", text.encode()))
    ply = "ply\nformat ascii 1.0\nelement vertex %d\nproperty double x\nproperty double y\nproperty double z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n" % len(face)
    cases.append(("face.ply", (ply + "".join("%r %r %r\n" % point for point in face) + "%d %s\n" % (len(face), " ".join(map(str, range(len(face)))))).encode()))
with open(FIXTURES) as handle:
    fixtures = json.load(handle)
for row in fixtures["models"] + fixtures["refusals"]:
    data = base64.b64decode(row["base64"]) if "base64" in row else row["text"].encode()
    for _ in range(150):
        copy = bytearray(data)
        for _ in range(random.randint(1, 3)):
            at = random.randrange(len(copy) + 1)
            action = random.random()
            if action < 0.3:
                del copy[at:at + random.randint(1, 8)]
            elif action < 0.6:
                copy[at:at] = random.choice([b" ", b"\n", b"9", b"-", b"/", b"e99", b"\\\n", b"\r", b'"', b","])
            elif at < len(copy):
                copy[at] = random.choice([random.randrange(256), ord(random.choice("0123456789 .-/\nfv"))])
        cases.append((row["name"], bytes(copy)))

listing = os.path.join(target, "cases.tsv")
with open(listing, "w") as handle:
    handle.write("".join("%s\t%s\n" % (name, base64.b64encode(data).decode()) for name, data in cases))
with open(os.path.join(target, "rust.txt"), "w") as handle:
    subprocess.run([rust, listing], check=True, stdout=handle)
bun = os.path.expanduser("~/.local/share/semio/launcher/bin/bun")
sys.exit(subprocess.run([bun, os.path.join(TICKET, "model-import-differential.ts"), target], cwd=ROOT).returncode)
