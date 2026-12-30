"""🔤️ Names a norm uses that the compiled frozen state does not know and the judged tree does not define.

usage: python3 -I new-names.py <tree> [--base=<frozen tree>] [--overlay=<folder>] [<norm>|shared ...]

`new`: neither a name of the base norm folder nor defined in the norm or the shared norm crates of the tree. `gone`: defined in the base, no longer defined in the tree, still used.
Judges names only: no types, no visibility, no argument counts. One process, reads only.
"""
import os
import pathlib
import re
import sys

NORM = "✏️s/🔌️plugins/📕️norm"
ARTIFACTS = NORM + "/🗿️artifacts"
SKIPPED = {"target", "node_modules", "🗑️generated"}
WORD = re.compile(r"\b[A-Za-z_]\w{2,}")
DEFINED = re.compile(r"\b(?:fn|struct|enum|trait|type|const|static|mod|union|macro_rules!)\s+(?:mut\s+)?(?:r#)?([A-Za-z_]\w*)")
NOISE = re.compile(r"//[^\n]*|/\*.*?\*/|b?r(#+)\".*?\"\1|b?r\"[^\"]*\"|b?\"(?:\\.|[^\"\\])*\"|'(?:\\[^\n]{1,8}?|[^\\'\n])'", re.S)
BINDINGS = [re.compile(p, re.M) for p in (
    r"\b([a-z_]\w*)\s*:(?!:)", r"\blet\s+(?:mut\s+)?(\w+)", r"^\s*([A-Z]\w*)\s*(?:,|\{|\(|=|$)", r"[{,]\s*([A-Z]\w*)\s*(?=[,{}(=])",
    r"\blet\s+(?:mut\s+)?\w*\s*\(([^=]*?)\)\s*(?::[^=]*)?=", r"\|([^|\n]*)\|", r"\bfor\s+([^{]*?)\s+in\b", r"\b(?:Some|Ok|Err)\(([^()]*)\)",
    r"\blet\s+(?:Some\(|Ok\()?\[([^\]]*)\]", r"\bas\s+([A-Za-z_]\w*)", r"<([^<>;{}()]*)>\s*(?:\(|for\b)", r"'([a-z_]\w*)", r"(?:^|[(,{|])([^=\n;]*?)\s*(?:if\b[^=\n]*)?=>", r"\$(\w+)")]


def blank(text):
    return NOISE.sub(lambda m: '""' + "\n" * m[0].count("\n"), text)


def sources(root, sub, outside=()):
    for folder, folders, names in os.walk(root / sub):
        folders[:] = [f for f in folders if f not in SKIPPED and f not in outside]
        for name in names:
            if name.endswith(".rs"):
                yield pathlib.Path(folder, name)


def tree(root, sub, overlay=None, outside=()):
    files = {p.relative_to(root): p for p in sources(root, sub, outside)}
    if overlay:
        files |= {p.relative_to(overlay): p for p in sources(overlay, sub, outside)}
    return {k: blank(p.read_text()) for k, p in files.items()}


def collect(pattern, texts):
    return {w for t in texts for w in pattern.findall(t)}


def main():
    given = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) for a in sys.argv[1:] if a.startswith("--"))
    root, base = pathlib.Path(given[0]).resolve(), pathlib.Path(options.get("base", pathlib.Path.home() / "norm-frozen")).resolve()
    overlay = pathlib.Path(options["overlay"]).resolve() if "overlay" in options else None
    folders = {re.sub(r"^[^a-z]+", "", f): f"{ARTIFACTS}/{f}" for f in sorted(os.listdir(root / ARTIFACTS)) if (root / ARTIFACTS / f).is_dir()}
    asked = given[1:] or ["shared", *folders]
    shared = tree(root, NORM, overlay, {"🗿️artifacts"})
    frozen = tree(base, NORM, None, {"🗿️artifacts"})
    common, before = collect(DEFINED, shared.values()), collect(DEFINED, frozen.values())
    total = 0
    for norm in asked:
        now = shared if norm == "shared" else tree(root, folders[norm], overlay)
        old = frozen if norm == "shared" else tree(base, folders[norm])
        defined, known = common | collect(DEFINED, now.values()), collect(WORD, old.values())
        bound = {w for p in BINDINGS for t in now.values() for g in p.findall(t) for w in WORD.findall(g)}
        lost = (before | collect(DEFINED, old.values())) - defined - bound
        hits = {}
        for path, text in sorted(now.items()):
            for number, line in enumerate(text.split("\n"), 1):
                for word in WORD.findall(line):
                    kind = "gone" if word in lost else "new" if word not in known and word not in defined and word not in bound else None
                    if kind:
                        hits.setdefault((kind, word), []).append((path, number, line.strip()[:140]))
        print(f"== {norm}: {len(now)} files, base {len(old)} files, {len(hits)} names", flush=True)
        for (kind, word), places in sorted(hits.items()):
            print(f"{kind} {word} ({len(places)}) {places[0][0]}:{places[0][1]} | {places[0][2]}")
        total += len(hits)
    print(f"names: {total}")


main()
