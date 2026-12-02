import json, re, os
ROOT = "/Users/ueli/Documents/semio"
HUB = ROOT + "/🌎️hub"

def read(p):
    return open(p, encoding="utf8").read()

def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf8").write(s)

def manifest(workspace_depth, name, description, lib_up, deps, role="hub", extra=""):
    ws = "/".join([".."] * workspace_depth)
    lib = "/".join([".."] * lib_up) + "/🦀️.rs"
    body = "\n".join(f"{d} = {{ workspace = true }}" for d in deps)
    return f'''[package]
workspace = "{ws}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{description}"

[lints]
workspace = true

[package.metadata.semio]
role = "{role}"

[lib]
path = "{lib}"

[dependencies]
{body}
{extra}'''

def hub_register(members, deps, member_after, dep_after):
    p = HUB + "/Cargo.toml"
    s = read(p)
    for m in members:
        line = f'    "{m}",\n'
        if line in s:
            continue
        a = f'    "{member_after}",\n'
        assert a in s, member_after
        s = s.replace(a, a + line, 1)
        member_after = m
    for name, path in deps:
        line = f'{name} = {{ path = "{path}" }}\n'
        if line in s:
            continue
        i = s.index(dep_after)
        j = s.index("\n", i) + 1
        s = s[:j] + line + s[j:]
        dep_after = line
    write(p, s)

def lock_load(p):
    s = read(p)
    head, *blocks = re.split(r"(?m)^\[\[package\]\]\n", s)
    return head, blocks

def lock_name(b):
    return re.search(r'name = "([^"]+)"', b).group(1)

def lock_block(name, deps):
    d = "".join(f' "{x}",\n' for x in sorted(set(deps)))
    return f'name = "{name}"\nversion = "0.1.0"\ndependencies = [\n{d}]\n\n'

def lock_apply(p, add=None, set_deps=None, drop=()):
    head, blocks = lock_load(p)
    blocks = [b.rstrip("\n") + "\n" for b in blocks]
    def find(n):
        ix = [k for k, b in enumerate(blocks) if lock_name(b) == n]
        assert len(ix) == 1, (n, ix)
        return ix[0]
    for n in drop:
        del blocks[find(n)]
    for n, deps in (set_deps or {}).items():
        k = find(n)
        old = blocks[k]
        new = "".join(f' "{x}",\n' for x in sorted(set(deps)))
        m = re.search(r'(?s)dependencies = \[\n(.*?)\]\n', old)
        blocks[k] = old[:m.start(1)] + new + old[m.end(1):] if m else old + f"dependencies = [\n{new}]\n"
    for n, deps in (add or {}).items():
        assert not any(lock_name(b) == n for b in blocks), n
        k = next((k for k, b in enumerate(blocks) if lock_name(b) > n), len(blocks))
        blocks.insert(k, lock_block(n, deps).rstrip("\n") + "\n")
    write(p, head + "\n".join("[[package]]\n" + b for b in blocks))

def lock_deps(p, name):
    _, blocks = lock_load(p)
    for b in blocks:
        if lock_name(b) == name:
            m = re.search(r'(?s)dependencies = \[\n(.*?)\]\n', b)
            return re.findall(r'"([^"]+)"', m.group(1)) if m else []
    raise KeyError(name)

def owners_apply(add=(), drop=()):
    p = ROOT + "/📋️build-owners.json"
    d = json.loads(read(p))
    o = [x for x in d["owners"] if x["name"] not in drop and x["name"] not in {a[0] for a in add}]
    for name, root in add:
        e = {"name": name, "root": root, "manifest": root + "/Cargo.toml", "packages": []}
        i = next((k for k in range(1, len(o)) if o[k]["name"].startswith("semio-") and o[k]["name"] > name and o[k - 1]["name"] < name), None)
        o.insert(i if i is not None else len(o), e)
    d["owners"] = o
    write(p, json.dumps(d, indent=2, ensure_ascii=False) + "\n")

import glob as _glob

def manifest_deps(path):
    names, on = [], False
    for line in read(path).splitlines():
        if line.startswith("["):
            on = line.strip() in ("[dependencies]", "[dev-dependencies]")
        elif on:
            m = re.match(r"([A-Za-z0-9_.-]+)\s*=", line)
            if m:
                names.append(m.group(1))
    return names

def lock_names(deps, alias=None):
    alias = alias or {}
    return [alias.get(d, d) for d in deps]

def all_locks(marker):
    out = []
    for p in _glob.glob(ROOT + "/**/Cargo.lock", recursive=True):
        if "/node_modules/" in p or "/.cache/" in p or "/🎫️tickets/" in p:
            continue
        if f'name = "{marker}"' in read(p):
            out.append(p)
    return out

def fw_members(new_dirs, after_dir):
    for cp, prefix in [(ROOT + "/Cargo.toml", ""), (ROOT + "/🧰️framework/Cargo.toml", "🧰️framework/")]:
        s = read(cp)
        full = lambda d: d[len(prefix):] if prefix else d
        anchor = f'    "{full(after_dir)}",\n'
        assert anchor in s, (cp, after_dir)
        add = "".join(f'    "{full(d)}",\n' for d in new_dirs if f'    "{full(d)}",\n' not in s)
        write(cp, s.replace(anchor, anchor + add, 1))

def register_new(new, edges, marker, after_dir, alias=None):
    """new: {name: (dir, deps)}; edges: {existing package: [new names]}"""
    fw_members([d for d, _ in new.values()], after_dir)
    for lp in all_locks(marker):
        present = {lock_name(b) for b in lock_load(lp)[1]}
        known = present | set(new)
        lock_apply(lp, add={n: [x for x in lock_names(deps, alias) if x in known] for n, (d, deps) in new.items()}, set_deps={p: lock_deps(lp, p) + e for p, e in edges.items()})
    owners_apply(add=[(n, d) for n, (d, deps) in new.items()])
