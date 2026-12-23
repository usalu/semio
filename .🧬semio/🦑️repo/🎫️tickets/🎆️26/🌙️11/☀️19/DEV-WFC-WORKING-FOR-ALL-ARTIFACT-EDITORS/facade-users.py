"""🔎 Lists names that Rust sources take from `semio_framework::` although the framework facade does not name them. Run it before a build. Usage: python3 facade-users.py"""
import glob, os, re

facade = open(glob.glob("🧰️framework/📦️packages/🦀️rust/🦀️.rs")[0], encoding="utf-8").read()
known = set(re.findall(r"\w+", facade))
lost = {}
for root in ("🧰️framework", "✏️s", "🌎️hub"):
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in (".cache", "node_modules", "target", "🤖️generated")]
        for path in (os.path.join(folder, name) for name in files if name.endswith(".rs")):
            text = open(path, encoding="utf-8", errors="replace").read()
            names = set(re.findall(r"\bsemio_framework::([A-Za-z_][A-Za-z0-9_]*)", text))
            for group in re.findall(r"\bsemio_framework::\{([^{}]*)\}", text):
                names |= {part.split(" as ")[0].split("::")[0].strip() for part in group.split(",")} - {"", "self", "*"}
            for name in names - known:
                lost.setdefault(name, []).append(path)
for name, users in sorted(lost.items()):
    print(name, len(users), *users[:4], sep="\n    ")
