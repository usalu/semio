"""⏪ Puts the XLSX artifact of commit 50d29c53c11 (27 December 2026, the last one without half-sent work of g1-m11) into a second laid source, `play-december-xlsx-folder`, for the components that the newer one blocks: replaces every file that both hold, adds the old files its crates mount, removes the crate that came later, and takes the dependencies that came later out of the hub's lock. Usage: python3 -I xlsx-of-december-27.py <unpacked git archive> [--check]"""
import json, os, re, shutil, sys

old_root, check = os.path.abspath(sys.argv[1]), "--check" in sys.argv
root = os.path.expanduser("~/.local/share/semio/play-december-xlsx-folder" if not check else "~/.local/share/semio/play-whole-folder")
part = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
old, mine = f"{old_root}/{part}", f"{root}/{part}"


def crates(folder):
    found = {}
    for base, _, files in os.walk(folder):
        if "Cargo.toml" in files:
            text = open(os.path.join(base, "Cargo.toml"), encoding="utf8").read()
            if name := re.search(r'^name\s*=\s*"([^"]+)"', text, re.M):
                sections = re.split(r"^\[(?:dev-|build-)?dependencies\]", text, flags=re.M)[1:]
                found[name[1]] = {row for section in sections for row in re.findall(r"^([\w-]+)(?:\.workspace)?\s*=", section.split("\n[")[0], re.M)}
    return found


before, after = crates(mine), crates(old)
rows = json.load(open("closures/whole.json"))
touched = [row["component"] for row in rows if any("-xlsx" in name for name in row["names"])]
print("components with XLSX:", touched)
later = set(before) - set(after)
less = {name: before[name] - after[name] for name in before if name in after and before[name] - after[name]}
more = {name: after[name] - before[name] for name in before if name in after and after[name] - before[name]}
assert not more, more
lock_path = f"{root}/🌎️hub/Cargo.lock"
packages = open(lock_path, encoding="utf8").read().split("[[package]]\n")
locks = [os.path.join(base, "Cargo.lock") for base, _, files in os.walk(root) if "Cargo.lock" in files]
print("locks with XLSX:", [os.path.relpath(path, root) for path in locks if "stdio-xlsx" in open(path, encoding="utf8").read()])
for i, block in enumerate(packages):
    name = (re.search(r'^name = "([^"]+)"', block, re.M) or [None, None])[1]
    if name in later:
        packages[i] = None
    elif name in less:
        for gone in less[name]:
            block = block.replace(f' "{gone}",\n', "")
        packages[i] = block
text = "[[package]]\n".join(block for block in packages if block is not None)
for name in later:
    assert f'"{name}"' not in text, name
workspace = open(f"{root}/🌎️hub/Cargo.toml", encoding="utf8").read()
print("later crates:", later, "| named by the hub's manifest:", [name for name in later if name in workspace], "| fewer dependencies:", {name[22:]: sorted(names) for name, names in less.items()})
if check:
    sys.exit(0)
shutil.rmtree(mine)
shutil.copytree(old, mine)
with open(lock_path, "w", encoding="utf8") as file:
    file.write(text)
print("done")
