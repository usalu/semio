import os, tomllib, sys
sys.dont_write_bytecode = True
root = "/home/deck/semio"

def fmt(name, spec):
    if isinstance(spec, str): return f'{name} = "{spec}"'
    parts = []
    for k, v in spec.items():
        if isinstance(v, bool): parts.append(f"{k} = {str(v).lower()}")
        elif isinstance(v, list): parts.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
        else: parts.append(f'{k} = "{v}"')
    return f"{name} = {{ {', '.join(parts)} }}"

def resolver(ws_dir, crate_dir):
    ws = tomllib.load(open(ws_dir + "/Cargo.toml", "rb"))["workspace"]["dependencies"]
    def resolve(name, spec):
        if isinstance(spec, str): return spec
        spec = dict(spec)
        if spec.pop("workspace", False):
            base = dict(ws[name]) if isinstance(ws[name], dict) else {"version": ws[name]}
            if "path" in base: base["path"] = os.path.normpath(os.path.join(ws_dir, base["path"]))
            base["features"] = base.get("features", []) + spec.pop("features", [])
            if spec.pop("optional", False): base["optional"] = True
            base.update(spec)
            if not base["features"]: del base["features"]
            return base
        if "path" in spec: spec["path"] = os.path.normpath(os.path.join(crate_dir, spec["path"]))
        return spec
    return resolve

def manifest(ws_dir, crate_dir, name, lib_name, lib_path, extra_tests, drop_tests=(), extra_dev=None):
    m = tomllib.load(open(crate_dir + "/Cargo.toml", "rb"))
    res = resolver(ws_dir, crate_dir)
    L = ["[package]", f'name = "{name}"', 'version = "0.1.0"', 'edition = "2021"', 'rust-version = "1.95"', "", "[workspace]", "", "[lib]", f'name = "{lib_name}"', f'path = "{lib_path}"', ""]
    for sec in ("dependencies", "dev-dependencies"):
        L.append(f"[{sec}]")
        d = dict(m.get(sec, {}))
        if sec == "dev-dependencies" and extra_dev: d.update(extra_dev)
        for n, s in d.items(): L.append(fmt(n, res(n, s)))
        L.append("")
    for tgt, tv in m.get("target", {}).items():
        for sec in ("dependencies", "dev-dependencies"):
            if sec in tv:
                L.append(f"[target.'{tgt}'.{sec}]")
                for n, s in tv[sec].items(): L.append(fmt(n, res(n, s)))
                L.append("")
    L.append("[features]")
    for k, v in m.get("features", {}).items(): L.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
    L.append("")
    for t in m.get("test", []):
        if t["name"] in drop_tests: continue
        L += ["[[test]]", f'name = "{t["name"]}"']
        if "required-features" in t: L.append("required-features = [" + ", ".join(f'"{x}"' for x in t["required-features"]) + "]")
        L += [f'path = "{os.path.normpath(os.path.join(crate_dir, t["path"]))}"', ""]
    for name_, feats, path in extra_tests:
        L += ["[[test]]", f'name = "{name_}"']
        if feats: L.append("required-features = [" + ", ".join(f'"{x}"' for x in feats) + "]")
        L += [f'path = "{path}"', ""]
    return "\n".join(L)
