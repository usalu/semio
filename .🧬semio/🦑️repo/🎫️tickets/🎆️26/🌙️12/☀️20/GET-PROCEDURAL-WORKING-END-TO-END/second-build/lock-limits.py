"""📏️ The crate limits of the component closure without Cargo: walks the hub lock and the extension locks from the component crates to their path crates and hands them to source-limits.ts as a plan. Over-includes development dependencies and judges default features only. Exit 1 when a crate is over a limit. Usage: python3 lock-limits.py <tree>"""
import glob, json, os, re, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
ticket = os.path.dirname(here)
tree = os.path.abspath(sys.argv[1])
out = os.path.join(ticket, "🗑️generated", "second-build", "lock-limits-" + os.path.basename(tree))
os.makedirs(out, exist_ok=True)


def section(text, name):
    found = re.search(rf"^\[{re.escape(name)}\]\s*$(.*?)(?=^\[|\Z)", text, re.M | re.S)
    return found.group(1) if found else ""


crates = {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(tree, top)):
        names[:] = [n for n in names if n not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
        if "Cargo.toml" in files:
            text = open(os.path.join(directory, "Cargo.toml"), encoding="utf-8").read()
            found = re.search(r'^name\s*=\s*"(.*?)"', section(text, "package"), re.M)
            if found:
                crates.setdefault(found.group(1), (directory, text))

extensions = [os.path.dirname(p) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.lock", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.lock") for p in glob.glob(os.path.join(glob.escape(tree), pattern))]
used = set()
for workspace, roots in [(os.path.join(tree, "🌎️hub"), ["semio-hub-procedural-component", "semio-hub-flow-component", "semio-hub-playbook-component"]), *((folder, None) for folder in extensions)]:
    needs = {}
    for block in open(os.path.join(workspace, "Cargo.lock"), encoding="utf-8").read().split("[[package]]")[1:]:
        listed = re.search(r"dependencies = \[(.*?)\]", block, re.S)
        needs.setdefault(re.search(r'name = "(.*?)"', block).group(1), set()).update(w.split()[0] for w in re.findall(r'"(.*?)"', listed.group(1) if listed else ""))
    waiting, seen = list(roots or needs), set()
    while waiting:
        name = waiting.pop()
        if name not in seen:
            seen.add(name)
            waiting += needs.get(name, ())
    used |= seen

packages, lines = [], []
for name in sorted(used & set(crates)):
    directory, text = crates[name]
    lib, package = section(text, "lib"), section(text, "package")
    path = re.search(r'^path\s*=\s*"(.*?)"', lib, re.M)
    source = os.path.normpath(os.path.join(directory, path.group(1) if path else "src/lib.rs"))
    if not os.path.isfile(source):
        continue
    boundary = {key: int(value) for key, value in re.findall(r"^([\w-]+)\s*=\s*(\d+)", section(text, "package.metadata.semio.rust-source-boundary"), re.M)}
    kind = "proc-macro" if re.search(r"^proc-macro\s*=\s*true", lib, re.M) else "lib"
    targets = [{"kind": [kind], "src_path": source, "name": name.replace("-", "_")}]
    packages.append({"name": name, "source": None, "manifest_path": os.path.join(directory, "Cargo.toml"), "targets": targets, "metadata": {"semio": {"rust-source-boundary": boundary}} if boundary else None})
    default = re.search(r"^default\s*=\s*\[(.*?)\]", section(text, "features"), re.M | re.S)
    lines.append(f"{name} ({directory})\t{','.join(re.findall(chr(34) + '(.*?)' + chr(34), default.group(1))) if default else ''}")
metadata, listed, plan = (os.path.join(out, n) for n in ("metadata.json", "tree.txt", "plan.json"))
json.dump({"packages": packages}, open(metadata, "w", encoding="utf-8"))
open(listed, "w", encoding="utf-8").write("\n".join(lines) + "\n")
json.dump([{"metadata": metadata, "platform": "wasm32-wasip2", "selections": [{"title": "lock closure", "tree": listed}]}], open(plan, "w", encoding="utf-8"))
print(f"[lock-limits] {len(packages)} path crates in the closure", flush=True)
bun = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
sys.exit(subprocess.run([bun, os.path.join(ticket, "source-limits.ts"), tree, plan]).returncode)
