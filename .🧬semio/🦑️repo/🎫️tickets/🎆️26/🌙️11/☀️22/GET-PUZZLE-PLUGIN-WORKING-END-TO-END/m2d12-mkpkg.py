import tomllib, os, sys, re
root = "/home/deck/semio"
w2 = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d"
s2 = w2 + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
mut = s2 + "/🧬️schema/🧬️mutations"
host = s2 + "/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust"
out = sys.argv[1]
ws = tomllib.load(open(w2 + "/Cargo.toml", "rb"))["workspace"]["dependencies"]
real = tomllib.load(open(host + "/Cargo.toml", "rb"))
def resolve(name, spec):
    if isinstance(spec, dict) and spec.get("workspace"):
        base = dict(ws[name]) if isinstance(ws[name], dict) else {"version": ws[name]}
        if "path" in base: base["path"] = os.path.normpath(os.path.join(w2, base["path"]))
        base["features"] = base.get("features", []) + list(spec.get("features", []))
        if not base["features"]: del base["features"]
        if spec.get("optional"): base["optional"] = True
        return base
    if isinstance(spec, dict) and "path" in spec:
        spec = dict(spec); spec["path"] = os.path.normpath(os.path.join(host, spec["path"]))
    return spec
def fmt(name, spec):
    if isinstance(spec, str): return f'{name} = "{spec}"'
    parts = []
    for k, v in spec.items():
        if isinstance(v, bool): parts.append(f"{k} = {str(v).lower()}")
        elif isinstance(v, list): parts.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
        else: parts.append(f'{k} = "{v}"')
    return f"{name} = {{ {', '.join(parts)} }}"
lines = ['[package]', 'name = "m2d12-mutations"', 'version = "0.1.0"', 'edition = "2021"', 'rust-version = "1.95"', '', '[workspace]', '', '[lib]', 'name = "semio_s_artifact_puzzle_2d_mutations"', 'path = "lib.rs"', '', '[dependencies]']
for n, s in real["dependencies"].items(): lines.append(fmt(n, resolve(n, s)))
lines += ['', '[features]']
for k, v in real["features"].items(): lines.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
lines += ['', '[dev-dependencies]']
for n, s in real.get("dev-dependencies", {}).items(): lines.append(fmt(n, resolve(n, s)))
lines += ['', '[[test]]', 'name = "retained-mutation"', 'required-features = ["testkit"]', f'path = "{mut}/🧳️retained/🧪️tests/🦀️.rs"', '']
open(out + "/Cargo.toml", "w").write("\n".join(lines))
mirror_dir = host + "/🪞️mirror"
mirror = open(mirror_dir + "/🦀️.rs").read()
def absolute(match):
    rel = match.group(1)
    if rel == ".": return match.group(0)
    return '#[path = "' + os.path.normpath(os.path.join(mirror_dir, rel)) + '"]'
mirror = re.sub(r'#\[path = "([^"]*)"\]', absolute, mirror)
open(out + "/mirror.rs", "w").write(mirror)
lib = open(host + "/🦀️.rs").read().replace('#[path = "🪞️mirror/🦀️.rs"]', '#[path = "mirror.rs"]')
open(out + "/lib.rs", "w").write(lib)
