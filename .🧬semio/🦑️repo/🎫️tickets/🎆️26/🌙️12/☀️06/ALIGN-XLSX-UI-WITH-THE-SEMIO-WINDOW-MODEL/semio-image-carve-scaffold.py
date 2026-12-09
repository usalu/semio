#!/usr/bin/env python3
"""Scaffolds the per-dialect app libraries and registration crates of stdio-semio and stdio-image (split-app-fleet carve).

Edits: the composition owner authority (appLibraries), two empty-region Cargo manifests per library, the hub workspace members and build-owners.json. The generator (`composition prepare`) then writes the Rust sources and fills the dependency regions."""
import json, re, sys
R = "/Users/ueli/Documents/semio"
H = f"{R}/🌎️hub"
S = f"{H}/🧩️compositions/🗄️stdio"
AUTH = f"{S}/🧩️composition/🔣️.json"

def variants(path, enum):
    src = open(path).read()
    body = src.split(f"pub enum {enum}: PluginApp {{")[1].split("\n    }\n}")[0]
    return re.findall(r"^\s+(\w+)\((VcsArtifactApp<(?:Editor|Viewer)App<([\w:]+)>>)\)", body, re.M)

def plan_semio():
    rows = variants(f"{S}/🧩️extensions/🧿️semio/🦀️.rs", "StdioSemioApps")
    cargo = open(f"{H}/Cargo.toml").read()
    emoji = {m.group(2): m.group(1) for m in re.finditer(r'semio-s-artifact-stdio-semio-(\w+) = \{ path = "[^"]*/🪆️subsets/([^/]+)/', cargo)}
    emoji = {k: v for k, v in ((m.group(1), m.group(2)) for m in re.finditer(r'semio-s-artifact-stdio-semio-(\w+) = \{ path = "[^"]*/🪆️subsets/([^/]+)/', cargo))}
    groups = {}
    for variant, _, ty in rows:
        sub = re.sub(r"(Editor|Viewer)$", "", variant)[5:].lower() or "any"
        groups.setdefault(sub, []).append(variant)
    libs = []
    for sub, vs in groups.items():
        folder = emoji.get(sub, "🌐️any") if sub != "any" else "🌐️any"
        if sub != "any":
            folder = emoji[sub]
        libs.append(dict(name=sub, root=f"🗃️apps/🧿️semio/{folder}/🦀️.rs", enum="StdioSemio" + sub.capitalize() + "Apps", variants=vs, pkg=f"semio-hub-stdio-semio-{sub}", desc=f"Mounted Stdio semio {sub} app dispatch"))
    return libs

def plan_image():
    rows = variants(f"{S}/🧩️extensions/🖼️image/🦀️.rs", "StdioImageApps")
    folders = {"png": "📷️png", "jpg": "📸️jpg", "bmp": "🪟️bmp", "tiff": "🖼️tiff", "gif": "🎞️gif", "svg": "🎨️svg"}
    groups = {}
    for variant, _, ty in rows:
        fmt = ty.split("::")[0].split("_")[-1]
        groups.setdefault(fmt, []).append(variant)
    return [dict(name=f, root=f"🗃️apps/{folders[f]}/🦀️.rs", enum=f"Stdio{f.capitalize()}Apps", variants=vs, pkg=f"semio-hub-stdio-{f}", desc=f"Mounted Stdio {f.upper()} app dispatch") for f, vs in groups.items()]

LIB = '''[package]
workspace = "{up}"
name = "{pkg}-apps"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{desc}"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework = {{ workspace = true }}
semio-framework-dispatch-macros = {{ workspace = true }}
semio-framework-hash = {{ workspace = true }}
semio-framework-job = {{ workspace = true }}
semio-framework-tool-run = {{ workspace = true }}
semio-os-kernel = {{ workspace = true }}
semio-plugin = {{ workspace = true }}
# 🧩️ Composition Dependencies
# /🧩️ Composition Dependencies
'''
REG = '''[package]
workspace = "{up}"
name = "{pkg}-registration"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "The {title} registrations, compiled apart from their apps"

[package.metadata.semio]
role = "hub"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework = {{ workspace = true }}
semio-os-kernel = {{ workspace = true }}
semio-plugin = {{ workspace = true }}
{pkg}-apps = {{ path = "../../../📦️packages/🦀️rust" }}
# 🧩️ Composition Dependencies
# /🧩️ Composition Dependencies
'''

def main():
    import os
    owners = json.load(open(AUTH))
    members, entries = [], []
    for owner_id, libs in (("stdio-semio", plan_semio()), ("stdio-image", plan_image())):
        owner = next(o for o in owners["owners"] if o["id"] == owner_id)
        owner["appLibraries"] = [dict(root=l["root"], enum=l["enum"], variants=l["variants"]) for l in libs]
        owner["shards"] = []
        for l in libs:
            base = os.path.dirname(f"{S}/{l['root']}")
            depth = len(os.path.relpath(base, H).split("/")) + 2
            for kind, tpl, up in (("lib", LIB, depth), ("reg", REG, depth + 1)):
                d = base + ("/📦️packages/🦀️rust" if kind == "lib" else "/🪪️registration/📦️packages/🦀️rust")
                os.makedirs(d, exist_ok=True)
                open(d + "/Cargo.toml", "w").write(tpl.format(up="/".join([".."] * up), pkg=l["pkg"], desc=l["desc"], title=l["desc"].replace("Mounted ", "").replace(" app dispatch", "")))
                rel = os.path.relpath(d, H)
                members.append(rel)
                entries.append((f"{l['pkg']}-{'apps' if kind == 'lib' else 'registration'}", rel))
    # preserve the authored key order of the owners: id, root, enum, label, main, appLibraries/shards
    json.dump(owners, open(AUTH, "w"), ensure_ascii=False, indent=2); open(AUTH, "a").write("\n")
    cargo = open(f"{H}/Cargo.toml").read()
    anchor = '    "🧩️compositions/🗄️stdio/🗃️apps/📊️xlsx/🪪️registration/📦️packages/🦀️rust",\n'
    assert anchor in cargo
    cargo = cargo.replace(anchor, anchor + "".join(f'    "{m}",\n' for m in sorted(members)))
    open(f"{H}/Cargo.toml", "w").write(cargo)
    owners_text = open(f"{R}/📋️build-owners.json").read()
    anchor = '      "name": "semio-hub-stdio-xlsx-registration",'
    i = owners_text.index(anchor); j = owners_text.index("    },\n", i) + len("    },\n")
    block = "".join(f'    {{\n      "name": "{n}",\n      "root": "🌎️hub/{r}",\n      "manifest": "🌎️hub/{r}/Cargo.toml",\n      "packages": []\n    }},\n' for n, r in sorted(entries))
    open(f"{R}/📋️build-owners.json", "w").write(owners_text[:j] + block + owners_text[j:])
    print(len(entries), "crates scaffolded")

if __name__ == "__main__":
    main()
