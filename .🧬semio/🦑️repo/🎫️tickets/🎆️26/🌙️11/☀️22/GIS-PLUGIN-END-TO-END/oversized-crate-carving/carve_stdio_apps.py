import sys, re, shutil, os
sys.path.insert(0, ".")
from carve_lib import *

S = "🧩️compositions/🗄️stdio"
SD = f"{HUB}/{S}"
D = [
    ("🌐️html", "StdioHtmlApps", "html", "Html", "HTML"),
    ("📝️md", "StdioMarkdownApps", "md", "Md", "Markdown"),
    ("📋️csv", "StdioCsvApps", "csv", "Csv", "CSV"),
    ("📑️tsv", "StdioTsvApps", "tsv", "Tsv", "TSV"),
    ("🔤️txt", "StdioTextApps", "txt", "Txt", "text"),
    ("🧬️json/🌐️any", "StdioJsonApps", "json-any", "JsonAny", "JSON"),
    ("🧬️json/🔒️i-json", "StdioIJsonApps", "json-i-json", "JsonIJson", "I-JSON"),
    ("🏷️xml/🌐️any", "StdioXmlApps", "xml-any", "XmlAny", "XML"),
    ("🏷️xml/✅️valid", "StdioValidXmlApps", "xml-valid", "XmlValid", "valid XML"),
]
ROLES = [("editor", "✏️", "Editor"), ("viewer", "👁️", "Viewer")]

def depth_up(ws):
    return ws + "/.."

libs = []
for d, enum, key, V, label in D:
    old = f"{SD}/🗃️apps/{d}"
    old_manifest = read(f"{old}/📦️packages/🦀️rust/Cargo.toml")
    oldname = f"semio-hub-stdio-{key}-apps"
    assert f'name = "{oldname}"' in old_manifest
    ws = re.search(r'workspace = "([^"]+)"', old_manifest).group(1)
    for role, emoji, R in ROLES:
        base = f"🗃️apps/{d}/{emoji}{role}"
        name = f"semio-hub-stdio-{key}-{role}-apps"
        rname = f"semio-hub-stdio-{key}-{role}-registration"
        new_enum = enum[:-4] + R + "Apps"
        m = old_manifest.replace(f'workspace = "{ws}"', f'workspace = "{depth_up(ws)}"', 1).replace(oldname, name, 1)
        m = re.sub(r'description = "[^"]*"', f'description = "Mounted Stdio {label} {role} app dispatch"', m, 1)
        write(f"{SD}/{base}/📦️packages/🦀️rust/Cargo.toml", m)
        region_m = re.search(r"# 🧩️ Composition Dependencies\n.*?# /🧩️ Composition Dependencies", old_manifest, re.S).group(0)
        reg = f'''[package]
workspace = "{depth_up(depth_up(ws))}"
name = "{rname}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "The Stdio {label} {role} registration, compiled apart from its app"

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
{name} = {{ path = "../../../📦️packages/🦀️rust" }}
{region_m}
'''
        write(f"{SD}/{base}/🪪️registration/📦️packages/🦀️rust/Cargo.toml", reg)
        libs.append(dict(base=base, name=name, rname=rname, enum=new_enum, variant=f"{V}{R}", old=old, oldname=oldname))
    shutil.rmtree(f"{old}/📦️packages")
    os.remove(f"{old}/🦀️.rs")
    if not os.listdir(old):
        os.rmdir(old)

p = f"{SD}/🧩️composition/🔣️.json"
s = read(p)
a = s.index('      "appLibraries": [\n')
b = s.index('      "shards": []', a)
blocks = []
for l in libs:
    blocks.append(f'        {{\n          "root": "{l["base"]}/🦀️.rs",\n          "enum": "{l["enum"]}",\n          "variants": [\n            "{l["variant"]}"\n          ]\n        }}')
s = s[:a] + '      "appLibraries": [\n' + ",\n".join(blocks) + "\n      ],\n" + s[b:]
write(p, s)

pr = f"{SD}/🔌️plugin/🦀️.rs"
s = read(pr)
a = s.index("    pub enum StdioApps: PluginApp {\n") + len("    pub enum StdioApps: PluginApp {\n")
b = s.index("    }\n}\n", a)
s = s[:a] + "".join(f"        {l['enum']}({l['name'].replace('-', '_')}::{l['enum']}),\n" for l in libs) + s[b:]
a = s.index("impl From<VcsArtifactApp<")
b = s.index("/// 🔌️ Builds the exact present")
s = s[:a] + s[b:]
def snake(n):
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", n).lower()
for l in libs:
    rc = l["rname"].replace("-", "_")
    role = "editor" if l["variant"].endswith("Editor") else "viewer"
    pat = re.compile(rf"    builder = builder\.{role}::<[^>]*::{l['variant']}>\([^\n]*\);\n")
    assert len(pat.findall(s)) == 1, l["variant"]
    s = pat.sub(f"    builder = builder.registered::<{rc}::{l['variant']}Create>({rc}::{snake(l['variant'])}_registration());\n", s)
write(pr, s)

pm = f"{SD}/📦️packages/🦀️rust/Cargo.toml"
s = read(pm)
s = re.sub(r"semio-hub-stdio-[a-z0-9-]+-apps = \{ path = \"[^\"]+\" \}\n", "", s)
anchor = "# /🧩️ Composition Dependencies\n"
i = s.index(anchor)
add = "".join(f'{l["name"]} = {{ path = "../../{l["base"]}/📦️packages/🦀️rust" }}\n' for l in libs) + "".join(f'{l["rname"]} = {{ path = "../../{l["base"]}/🪪️registration/📦️packages/🦀️rust" }}\n' for l in libs)
s = s[:i] + add + s[i:]
write(pm, s)

hub_members = [f'{S}/{l["base"]}/📦️packages/🦀️rust' for l in libs]
hub_members += [f'{S}/{l["base"]}/🪪️registration/📦️packages/🦀️rust' for l in libs]
hp = HUB + "/Cargo.toml"
s = read(hp)
s = re.sub(r'    "🧩️compositions/🗄️stdio/🗃️apps/[^"]*/📦️packages/🦀️rust",\n', lambda m: "" if "/✏️editor/" not in m.group(0) and "/👁️viewer/" not in m.group(0) else m.group(0), s)
anchor = '    "🧩️compositions/🗄️stdio/📦️packages/🦀️rust",\n'
i = s.index(anchor) + len(anchor)
s = s[:i] + "".join(f'    "{m}",\n' for m in hub_members) + s[i:]
write(hp, s)

owners_apply(drop={l["oldname"] for l in libs}, add=[(l["name"], f"🌎️hub/{S}/{l['base']}/📦️packages/🦀️rust") for l in libs] + [(l["rname"], f"🌎️hub/{S}/{l['base']}/🪪️registration/📦️packages/🦀️rust") for l in libs])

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
add = {}
for l in libs:
    add[l["name"]] = manifest_deps(f"{SD}/{l['base']}/📦️packages/🦀️rust/Cargo.toml")
    add[l["rname"]] = manifest_deps(f"{SD}/{l['base']}/🪪️registration/📦️packages/🦀️rust/Cargo.toml")
lp = HUB + "/Cargo.lock"
cur = lock_deps(lp, "semio-hub-stdio")
old = {l["oldname"] for l in libs}
lock_apply(lp, drop=old, add=add, set_deps={"semio-hub-stdio": [x for x in cur if x not in old] + [l["name"] for l in libs] + [l["rname"] for l in libs]})
print("done", len(libs))
