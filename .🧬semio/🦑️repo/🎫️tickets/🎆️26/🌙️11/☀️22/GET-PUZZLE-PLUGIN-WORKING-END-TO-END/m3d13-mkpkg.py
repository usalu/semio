import tomllib, os, sys, re
root = "/home/deck/semio"
w3 = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d"
s3 = w3 + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
mut = s3 + "/🧬️schema/🧬️mutations"
out = sys.argv[1]
ret = sys.argv[2] if len(sys.argv) > 2 else mut + "/🧳️retained"
ws = tomllib.load(open(w3 + "/Cargo.toml", "rb"))["workspace"]["dependencies"]
real = tomllib.load(open(mut + "/📦️packages/🦀️rust/Cargo.toml", "rb"))
def resolve(name, spec):
    if isinstance(spec, dict) and spec.get("workspace"):
        base = dict(ws[name]) if isinstance(ws[name], dict) else {"version": ws[name]}
        if "path" in base: base["path"] = os.path.normpath(os.path.join(w3, base["path"]))
        extra = [f for f in spec.get("features", [])]
        base["features"] = base.get("features", []) + extra
        if spec.get("optional"): base["optional"] = True
        return base
    if isinstance(spec, dict) and "path" in spec:
        spec = dict(spec); spec["path"] = os.path.normpath(os.path.join(mut + "/📦️packages/🦀️rust", spec["path"]))
    return spec
def fmt(name, spec):
    if isinstance(spec, str): return f'{name} = "{spec}"'
    parts = []
    for k, v in spec.items():
        if isinstance(v, bool): parts.append(f"{k} = {str(v).lower()}")
        elif isinstance(v, list): parts.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
        else: parts.append(f'{k} = "{v}"')
    return f"{name} = {{ {', '.join(parts)} }}"
lines = ['[package]', 'name = "m3d13-mutations"', 'version = "0.1.0"', 'edition = "2021"', 'rust-version = "1.95"', '', '[workspace]', '', '[lib]', 'name = "semio_s_artifact_puzzle_3d_mutations"', 'path = "lib.rs"', '', '[dependencies]']
for n, s in real["dependencies"].items(): lines.append(fmt(n, resolve(n, s)))
lines += ['', '[features]']
lines.append("testing = [" + ", ".join(f'"{x}"' for x in real["features"]["testing"]) + "]")
lines += ['', '[dev-dependencies]']
dev = dict(real["dev-dependencies"])
dev["semio-framework-value-clone-source-testing"] = {"path": os.path.normpath(os.path.join(root, "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust"))}
dev["semio-framework-trace"] = {"workspace": True}
for n, s in dev.items():
    r = resolve(n, s)
    if isinstance(r, dict) and "path" in r and not os.path.isabs(r["path"]): r["path"] = os.path.normpath(os.path.join(mut + "/📦️packages/🦀️rust", r["path"]))
    lines.append(fmt(n, r))
lines += ['', '[[test]]', 'name = "retained-mutation"', 'required-features = ["testing"]', f'path = "{ret}/🧪️tests/🦀️.rs"', '']
open(out + "/Cargo.toml", "w").write("\n".join(lines))
real = open(mut + "/🦀️.rs").read()
uses = [re.sub(r"^pub use", "use", l) for l in real.splitlines() if re.match(r"^(pub )?use semio_s_artifact_puzzle_3d_mutations_", l)]
src = "extern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as dsl;\nextern crate semio_os_kernel as store;\nextern crate semio_os_kernel as vcs;\nextern crate semio_framework_value_derive as value_derive;\nextern crate self as semio_s_artifact_puzzle_3d_mutations;\n\n"
src += f'#[path = "{mut}/🦀️.rs"]\nmod real;\npub use real::*;\nuse semio_s_artifact_puzzle_3d_diff::Puzzle3dDiff;\n' + "\n".join(uses) + "\n\n"
src += f'#[path = "{ret}/🦀️.rs"]\nmod retained;\npub use retained::Puzzle3dMutationPreparation;\n'
open(out + "/lib.rs", "w").write(src)
