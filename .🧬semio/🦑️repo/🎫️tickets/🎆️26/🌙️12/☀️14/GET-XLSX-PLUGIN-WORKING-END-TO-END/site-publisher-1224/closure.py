"""🕸️ Closure of live files an older clone needs for the publisher: `closure.py <clone> [--apply]`."""
import os, re, shutil, subprocess, sys
L = "/Users/ueli/Documents/semio"
F = "/Users/ueli/.l/3f08/xlsx-work/features-large"
C = sys.argv[1]
M = "🧰️framework/🛍️products/💻️os/🔨️modules"
E = f"{M}/📺️renderer/🧑‍🎨engine/🧱️elements"
D = f"{M}/🔌️plugin/🌐️browser-bundle/📦️distribution"
seeds = [f"{E}/🐚️Shell/🟦️.tsx", f"{E}/🏛️ShellHost/🪝️host-ports/🟦️.ts", f"{E}/🏛️ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx",
 f"{E}/🏛️ShellHost/🏗️dock-assembly/🧱️dock-model-and-persistence/🟦️.ts", f"{E}/🏛️ShellHost/✅️check-in-sync/🔸️auto-checkin-scheduler/🟦️.tsx",
 f"{E}/📌️ChromePanels/🟦️.tsx", f"{E}/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts", f"{M}/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts", f"{M}/🧑‍💻dev/🪝️host-ports/🟦️.ts",
 f"{M}/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts", f"{M}/🧑‍💻dev/🟦️.ts", f"{M}/🧑‍💻dev/🌐️site/📜️script.ts",
 f"{M}/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts"]
U = "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite"
seeds += [f"{U}/🌐️site-html/🟦️.ts", f"{U}/🗃️assets/🟦️.ts", f"{M}/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts", f"{M}/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts"]
for folder in (f"{M}/🧑‍💻dev/🌐️site", f"{D}/🗜️packed"):
    for base, _, files in os.walk(f"{L}/{folder}"):
        seeds += [os.path.relpath(os.path.join(base, f), L) for f in files]
statement = re.compile(r'(?:^|[;\n])\s*(?:import|export)\s+(type\s+)?([^;"\']*?)\s*from\s*["\'](\.{1,2}/[^"\']+)["\']|(?:import\(|new URL\(|(?:^|[;\n])\s*import\s+)\s*["\'](\.{1,2}/[^"\'$]+)["\']', re.S)

def read(path):
    return open(path, encoding="utf-8").read()

def exported(path, name, seen=()):
    text = read(path)
    n = re.escape(name)
    if re.search(rf"export\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:function\*?|const|let|var|class|type|interface|enum)\s+{n}\b", text) or re.search(rf"export\s+(?:type\s+)?\{{[^}}]*\b{n}\b[^}}]*\}}", text):
        return True
    if re.search(rf"export\s+(?:const|let)\s+[^;\n]*?,\s*{n}\s*[:=]", text):
        return True
    for star in re.findall(r'export\s+\*\s+from\s+["\'](\.[^"\']+)["\']', text):
        target = os.path.normpath(os.path.join(os.path.dirname(path), star))
        if target not in seen and os.path.isfile(target) and exported(target, name, seen + (target,)):
            return True
    return False

def differs(rel):
    return not os.path.isfile(f"{C}/{rel}") or open(f"{C}/{rel}", "rb").read() != open(f"{L}/{rel}", "rb").read()

todo, chosen, notes = list(seeds), {}, []
while todo:
    rel = todo.pop()
    if rel in chosen or not os.path.isfile(f"{L}/{rel}") or not differs(rel):
        continue
    chosen[rel] = True
    if not rel.endswith((".ts", ".tsx")):
        continue
    for m in statement.finditer(read(f"{L}/{rel}")):
        spec = m.group(3) or m.group(4)
        target = os.path.normpath(os.path.join(os.path.dirname(rel), spec))
        if not os.path.isfile(f"{L}/{target}"):
            continue
        if not os.path.isfile(f"{C}/{target}"):
            todo.append(target)
            continue
        clause = m.group(2) or ""
        braces = re.search(r"\{(.*)\}", clause, re.S)
        names = [p.strip().removeprefix("type ").split(" as ")[0].strip() for p in braces.group(1).split(",")] if braces else []
        missing = [n for n in names if n and not exported(f"{C}/{target}", n)]
        if missing and target not in chosen:
            notes.append(f"{target[-70:]} lacks {missing}")
            todo.append(target)
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
for rel in sorted(chosen):
    staged = os.path.exists(f"{F}/tree/{rel}")
    local = False
    if os.path.isfile(f"{C}/{rel}"):
        blob = subprocess.run(["git", "-C", L, "hash-object", f"{C}/{rel}"], capture_output=True, text=True, env=env).stdout.strip()
        local = subprocess.run(["git", "-C", L, "cat-file", "-e", blob], env=env).returncode != 0
    state = "new" if not os.path.isfile(f"{C}/{rel}") else "LOCAL" if local else "older"
    print(state, "STAGED" if staged else "", rel.replace(M + "/", ""))
    if "--apply" in sys.argv:
        assert not staged and not local, rel
        os.makedirs(os.path.dirname(f"{C}/{rel}"), exist_ok=True)
        shutil.copy2(f"{L}/{rel}", f"{C}/{rel}")
print(len(chosen), "files")
print("\n".join(notes))
