"""🔎️ Checks the norm folders of a tree before and after a sync: no .rs file declares a module twice, every Cargo.toml parses, and `names` proves that each semio_s_plugin_norm_app_surface name the norms use has a mounted definition.
usage: norm-tree-check.py <tree> modules|names [norm…] ; exit 1 names every finding. Needs Python 3.11 (tomllib).
@see ./norm-sync-all.sh"""
import os, re, sys, tomllib

NAMES = "en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 din18599 din16798 din4108 iso16757 vdi3805".split()
ARTIFACTS, REGISTRY = "✏️s/🔌️plugins/📕️norm/🗿️artifacts", "✏️s/🔌️plugins/📕️norm/📇️registry"
SKIPPED = ("node_modules", "target", ".cache")
NOISE = re.compile(r'//[^\n]*|/\*.*?\*/|\br(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\\\'])\'', re.S)
TOKEN = re.compile(r"(?P<cfg>#\[cfg[^\n]*?\]\s*(?=(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\b))|\bmod\s+(?P<name>\w+)\s*(?P<end>[;{])|(?P<brace>[{}])")
USE = re.compile(r"\bsemio_s_plugin_norm_app_surface::(\w+|\{(?:[^{}]|\{(?:[^{}]|\{[^{}]*\})*\})*\})")
MOUNT = re.compile(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\n]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?\bmod\s+(\w+)\s*;')


def read(path):
    """📖️ The text of a file."""
    with open(path, encoding="utf8") as source:
        return source.read()


def files(folder):
    """🗂️ Every .rs file and Cargo.toml below a folder."""
    for directory, folders, names in os.walk(folder):
        folders[:] = [name for name in folders if name not in SKIPPED]
        yield from (os.path.join(directory, name) for name in names if name.endswith(".rs") or name == "Cargo.toml")


def doubled(text):
    """👯️ Module names declared twice in one scope under the same cfg attribute."""
    scopes, seen, cfg, found = [0], set(), "", []
    for count, token in enumerate(TOKEN.finditer(NOISE.sub('""', text)), 1):
        if token["cfg"]:
            cfg += token["cfg"].strip()
        elif token["name"]:
            key = (scopes[-1], cfg, token["name"])
            found += [token["name"]] if key in seen else []
            seen.add(key)
            cfg = ""
            scopes += [count] if token["end"] == "{" else []
        elif token["brace"] == "{":
            scopes.append(count)
        elif len(scopes) > 1:
            scopes.pop()
    return found


def folder(tree, norm):
    """📁️ The artifact folder of one norm."""
    return os.path.join(tree, ARTIFACTS, next(name for name in os.listdir(os.path.join(tree, ARTIFACTS)) if name.endswith(norm)))


def modules(tree, norm):
    """🚫️ Findings of one norm that keep it from being synced or built."""
    for path in files(folder(tree, norm)):
        short = os.path.relpath(path, tree)
        if path.endswith(".rs"):
            yield from ("%s: module `%s` declared twice" % (short, name) for name in doubled(read(path)))
        else:
            try:
                tomllib.loads(read(path))
            except tomllib.TOMLDecodeError as error:
                yield "%s: does not parse: %s" % (short, error)


def mounted(tree):
    """🧷️ Every file the registry crates of a tree compile."""
    queue = []
    for manifest in (path for path in files(os.path.join(tree, REGISTRY)) if path.endswith("Cargo.toml")):
        root = tomllib.loads(read(manifest)).get("lib", {}).get("path", "src/lib.rs")
        queue.append(os.path.normpath(os.path.join(os.path.dirname(manifest), root)))
    seen = set()
    while queue:
        path = queue.pop()
        if path in seen or not os.path.isfile(path):
            continue
        seen.add(path)
        here = os.path.dirname(path)
        for written, name in MOUNT.findall(re.sub(r"//[^\n]*", "", read(path))):
            queue += [os.path.normpath(os.path.join(here, part)) for part in ([written] if written else [name + ".rs", name + "/mod.rs"])]
    return seen


def defined(tree):
    """📚️ Public names the mounted registry files define or re-export."""
    names = set()
    for path in mounted(tree):
        text = re.sub(r"//[^\n]*", "", read(path))
        names.update(re.findall(r"\bpub (?:const |async |unsafe )*(?:fn|struct|enum|trait|type|const|static|mod)\s+(\w+)", text))
        names.update(re.findall(r"macro_rules!\s+(\w+)", text))
        for used in re.findall(r"\bpub use ([^;]+);", text):
            names.update(re.findall(r"\w+", used))
    return names


def used(text):
    """🔗️ The first path segment of every app-surface name a file uses."""
    for match in USE.findall(re.sub(r"//[^\n]*", "", text)):
        if match[0] != "{":
            yield match
            continue
        depth, part = 0, ""
        for character in match[1:-1] + ",":
            if character == "," and not depth:
                head = re.match(r"\s*(\w+)", part)
                if head and head[1] != "self":
                    yield head[1]
                part = ""
            else:
                depth += {"{": 1, "}": -1}.get(character, 0)
                part += character


def unresolved(tree, norm, known):
    """❓️ Names the norm uses without a definition, and how many uses its viewer and editor have."""
    missing, uses = {}, {"viewer": 0, "editor": 0}
    for path in (path for path in files(folder(tree, norm)) if path.endswith(".rs")):
        side = next((key for key, mark in (("viewer", "/👁️viewer/"), ("editor", "/✏️editor/")) if mark in path), "other")
        for name in used(read(path)):
            uses[side] = uses.get(side, 0) + 1
            if name not in known:
                missing.setdefault(name, os.path.relpath(path, tree))
    return missing, uses


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[2] not in ("modules", "names"):
        sys.exit(__doc__)
    tree, mode, norms = sys.argv[1], sys.argv[2], sys.argv[3:] or NAMES
    findings, known, summary = [], defined(tree) if mode == "names" else set(), []
    for norm in norms:
        if mode == "modules":
            findings += list(modules(tree, norm))
        else:
            missing, uses = unresolved(tree, norm, known)
            findings += ["%s: `%s` has no definition (%s)" % (norm, name, where) for name, where in sorted(missing.items())]
            summary.append("%s %d/%d" % (norm, uses["viewer"], uses["editor"]))
    for finding in findings:
        print(finding)
    if mode == "names":
        print("names: viewer/editor uses " + ", ".join(summary) + "; unresolved %d" % len(findings))
    sys.exit(1 if findings else 0)
