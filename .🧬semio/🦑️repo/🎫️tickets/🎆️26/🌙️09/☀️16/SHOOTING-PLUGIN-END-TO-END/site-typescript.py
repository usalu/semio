"""🟦️ Takes the current TypeScript, styles and data of the framework from live into the build copy, so renderer and libraries match; the build tools, the dev product and everything Rust stay as compiled. Refuses when the interface version between browser and component differs. Usage (repo root): python3 -I <this file> <copy> [--dry]"""
import os, re, sys

copy, dry = os.path.abspath(sys.argv[1]), "--dry" in sys.argv
skipped = ("node_modules", "target", "🗑️generated", "🤖️generated", "🏃️process", "🧑‍💻dev", "🦑️repo", "📚️course")


def channel(root):
    found = set()
    for folder, folders, files in os.walk(os.path.join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")):
        folders[:] = [name for name in folders if name not in skipped and "🧪️test" not in name]
        for name in files:
            if name.endswith(".json"):
                found |= set(re.findall(r'"appChannelVersion"\s*:\s*\{[^}]*"const"\s*:\s*(\d+)', open(os.path.join(folder, name), encoding="utf8", errors="ignore").read()))
    return found


print("interface versions: copy", sorted(channel(copy)), "live", sorted(channel(".")))
if not channel(copy) or channel(copy) != channel("."):
    sys.exit("interface versions differ")
taken = 0
for base in ("🧰️framework/🔨️modules", "🧰️framework/📦️packages", "🧰️framework/🛍️products/💻️os"):
    for folder, folders, files in os.walk(base):
        folders[:] = [name for name in folders if name not in skipped]
        for name in files:
            if name.endswith((".ts", ".tsx", ".css", ".mjs", ".json", ".svg")) and name not in ("package.json", "📋️project.json"):
                source, target = os.path.join(folder, name), os.path.join(copy, folder, name)
                if os.path.islink(source):
                    continue
                data = open(source, "rb").read()
                if not os.path.exists(target) or open(target, "rb").read() != data:
                    taken += 1
                    if name.endswith(".json"): print(" ", os.path.join(folder, name))
                    if not dry:
                        os.makedirs(os.path.dirname(target), exist_ok=True)
                        if os.path.lexists(target):
                            os.remove(target)
                        open(target, "wb").write(data)
print(taken, "files")
