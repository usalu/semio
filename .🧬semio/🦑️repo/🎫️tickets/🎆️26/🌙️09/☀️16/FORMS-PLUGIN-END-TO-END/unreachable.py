"""🕸️ Lists the Rust files under the Forms sources that no crate reaches, and mounts that name no file: unreachable.py [repo root]. A `#[path]` inside an inline module resolves against that module's directory, which has to exist."""
import os, re, sys

os.chdir(sys.argv[1] if len(sys.argv) > 1 else ".")
ROOTS = ["✏️s/🔌️plugins/📋️forms", "🌎️hub/🧩️compositions/📋️forms", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural"]
SKIP = {"target", "node_modules", "🗑️generated"}


def files(root, suffix):
    for folder, folders, names in os.walk(root):
        folders[:] = [name for name in folders if name not in SKIP]
        yield from (os.path.join(folder, name) for name in names if name.endswith(suffix))


def code(text):
    return re.sub(r'(?s)//[^\n]*|/\*.*?\*/', "", text)


TOKEN = re.compile(r'#\[\s*path\s*=\s*"([^"]*)"\s*\]|\bmod\s+(\w+)\s*([;{])|([{}])|"(?:\\.|[^"\\])*"|r(#*)"(?s:.*?)"\5|\'(?:\\.|[^\\\'])\'|\binclude!\(\s*"([^"]+)"\s*\)')


def load(file, seen, broken):
    file = os.path.normpath(file)
    if file in seen:
        return
    seen.add(file)
    text = code(open(file, encoding="utf-8").read())
    base = os.path.dirname(file)
    pending, depth, stack = None, 0, []
    for match in TOKEN.finditer(text):
        path, name, form, brace, included = match[1], match[2], match[3], match[4], match[6]
        if path is not None:
            pending = path
        elif included:
            load_checked(os.path.join(base, included), file, seen, broken)
        elif name:
            folder = stack[-1][1] if stack else base
            if form == ";":
                stem = os.path.basename(file)
                owner = folder if stack or stem in ("lib.rs", "main.rs", "mod.rs", "🦀️.rs") else os.path.join(folder, stem[:-3])
                target = os.path.join(folder, pending) if pending else os.path.join(owner, name + ".rs")
                if not pending and not os.path.exists(target):
                    target = os.path.join(owner, name, "mod.rs")
                load_checked(target, file, seen, broken)
            else:
                depth += 1
                stack.append((depth, os.path.join(folder, pending if pending is not None else name)))
            pending = None
        elif brace == "{":
            depth += 1
        elif brace == "}":
            if stack and stack[-1][0] == depth:
                stack.pop()
            depth -= 1


def load_checked(target, source, seen, broken):
    if os.path.isfile(target):
        load(target, seen, broken)
    else:
        broken.add((source, target))


seen, broken = set(), set()
for root in ROOTS:
    for manifest in files(root, "Cargo.toml"):
        text = open(manifest, encoding="utf-8").read()
        folder = os.path.dirname(manifest)
        targets = [found[1] for section in re.split(r'(?m)^(?=\[)', text) if re.match(r'\[\[?(lib|bin|test|bench|example)\]', section) for found in [re.search(r'(?m)^path\s*=\s*"([^"]+)"', section)] if found]
        if not targets and "[package]" in text:
            targets = [p for p in ("src/lib.rs", "src/main.rs") if os.path.exists(os.path.join(folder, p))]
        for target in targets:
            load_checked(os.path.join(folder, target), manifest, seen, broken)
everything = {os.path.normpath(file) for root in ROOTS for file in files(root, ".rs")}
for file in sorted(everything - seen):
    print("unreachable", file)
for source, target in sorted(broken):
    print("missing", target, "<-", source)
print(len(everything - seen), "unreachable,", len(broken), "missing of", len(everything))
