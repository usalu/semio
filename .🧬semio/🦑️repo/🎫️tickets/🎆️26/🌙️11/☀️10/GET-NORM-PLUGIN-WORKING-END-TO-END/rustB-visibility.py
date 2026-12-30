"""🔒️ Paths, re-exports and struct fields of norm code that are not visible from where they are used; reading only.

Same arguments as rustB-names.py, whose module tree (with rustB-shapes.py) this uses: `python3 -I rustB-visibility.py [--before FILE OLD NEW] [path-part]...`.
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
__file__ = os.path.join(HERE, "rustB-shapes.py")
source = open(__file__, encoding="utf-8").read()
exec(source[:source.index("\nhits = {}\nfor root in roots:")])

ITEM = re.compile(r"\b(pub(?:\s*\([^)]*\))?\s*)?(?:(?:unsafe|async|const|extern\s+\"\d+\")\s+)*(fn|struct|enum|trait|type|const|static|union)\s+(?:mut\s+)?([A-Za-z_]\w*)")


def flat(text):
    """🫓️ `text` with everything inside braces blanked."""
    out, depth = [], 0
    for c in text:
        depth -= c == "}"
        out.append(c if not depth or c == "\n" else " ")
        depth += c == "{"
    return "".join(out)


def declared(module):
    if not hasattr(module, "declared"):
        module.declared = {}
        for m in ITEM.finditer(flat(getattr(module, "source", ""))):
            module.declared.setdefault(m.group(3), []).append(((m.group(1) or "").strip(), m.group(2)))
    return module.declared


def within(module, scope):
    return scope in module.ancestors()


def visible(vis, home, user):
    """👁️ Whether an item with `vis` declared in module `home` is visible in module `user`."""
    vis = vis.replace(" ", "")
    if vis == "pub":
        return True
    if vis == "pub(crate)":
        return user.root is home.root
    if vis == "pub(super)":
        return home.parent is not None and within(user, home.parent)
    if vis.startswith("pub(in"):
        target = resolve(home, vis[6:-1].split("::"), frozenset())
        return not target or target is OPEN or within(user, target[1])
    return within(user, home)


ASSOCIATED = {}
for root in list(CRATES.values()):
    for module in every(root):
        for header, fns in getattr(module, "visibilities", []):
            path = [s for s in header.split("::") if s]
            owner = locate_path(module, path, "structs") or locate_path(module, path, "enums")
            if owner:
                for vis, name in fns:
                    ASSOCIATED.setdefault((id(owner[0]), owner[1], name), []).append(((vis or "").strip(), module))


def walk_path(user, path, report):
    """🚶️ Follows `path` as written in `user`, reporting the first segment `user` may not see; returns the visibility of the item it ends at."""
    head = path[0]
    if head == "crate":
        current = user.root
    elif head == "self":
        current = user
    elif head == "super":
        current = user.parent
    else:
        target = resolve(user, [head], frozenset())
        current = target[1] if target and target[0] == "mod" else None
        if current is None:
            owner = locate(user, head, "structs") or locate(user, head, "enums")
            if owner and len(path) == 2:
                associated(user, owner, path[1], report)
            return None
    vis = "pub"
    for index, segment in enumerate(path[1:], 1):
        if current is None:
            return None
        if segment == "super":
            current = current.parent
            continue
        if segment in current.children and not (index + 1 == len(path) and offered_elsewhere(current, segment, user)):
            child = current.children[segment]
            if index + 1 == len(path) and current.globs and not visible(getattr(child, "vis", "pub"), current, user):
                return None
            vis = getattr(child, "vis", "pub")
            if not visible(vis, current, user):
                report("::".join(path[: index + 1]) + f" is a private module ({vis or 'private'})")
                return None
            current = child
        elif segment in declared(current):
            found = declared(current)[segment]
            vis = next((v for v, _ in found if visible(v, current, user)), None)
            if vis is None:
                report("::".join(path[: index + 1]) + f" is private ({found[0][0] or 'private'})")
                return None
            if index + 2 == len(path) and found[0][1] in ("struct", "enum"):
                associated(user, (current, segment), path[-1], report)
            return vis
        elif segment in current.uses and segment not in getattr(current, "inner", ()):
            target, public = current.uses[segment]
            if not public and not within(user, current):
                report("::".join(path[: index + 1]) + " is a private import")
                return None
            if target == [segment]:
                return None
            found = resolve(current, target, frozenset())
            if not found or found is OPEN:
                return None
            if found[0] != "mod":
                return None
            current = found[1]
        else:
            found = providers(current, segment, user, set())
            if found and not any(visible(v, home, user) for v, home in found):
                report("::".join(path[: index + 1]) + f" is private ({found[0][0] or 'private'})")
            return None
    return vis


def providers(module, name, user, seen):
    """🌐️ The declarations of `name` that the glob imports of `module` offer `user`."""
    seen.add(id(module))
    found = []
    for path, public in module.globs:
        if not (public or within(user, module)):
            continue
        target = glob_target(module, path)
        if target and target is not OPEN and target[0] == "mod" and id(target[1]) not in seen:
            found += [(v, target[1]) for v, _ in declared(target[1]).get(name, [])]
            found += providers(target[1], name, user, seen)
    return found


def offered_elsewhere(module, name, user):
    """🪞️ Whether `name` also names a visible item or import of another namespace in `module`."""
    child = module.children[name]
    if visible(getattr(child, "vis", "pub"), module, user):
        return False
    use = module.uses.get(name)
    return bool(use and (use[1] or within(user, module))) or any(visible(v, module, user) for v, _ in declared(module).get(name, []))


def associated(user, owner, name, report):
    found = ASSOCIATED.get((id(owner[0]), owner[1], name))
    if found and not any(visible(vis, home, user) for vis, home in found):
        report(f"{owner[1]}::{name} is private ({found[0][0] or 'private'})")


def field_visibilities(module, name):
    text = getattr(module, "source", "")
    for m in re.finditer(r"\bstruct\s+%s\b" % name, text):
        brace = re.compile(r"[\{;(]").search(text, m.end())
        if brace and brace.group(0) == "{":
            body = bare(text[brace.end() : matched(text, brace.start())])
            parts = [re.match(r"(pub(?:\s*\([^)]*\))?\s*)?(?:r#)?(\w+)\s*:", p) for p in split(body, True)]
            return {p.group(2): (p.group(1) or "").strip() for p in parts if p}
    return {}


PATH = re.compile(r"(?<![\w$.':])((?:crate|self|super|[A-Za-z_]\w*)(?:\s*::\s*[A-Za-z_]\w*)+)")
USE = re.compile(r"(?m)(\bpub(?:\s*\([^)]*\))?\s+)?\buse\s+([^;]+);")
JUDGED = {"path": 0, "import": 0, "field": 0}


def visibility_judge(module, hits):
    text = without_turbofish(bare(module.body))
    source = bare(getattr(module, "source", ""))

    def reporter(line):
        return lambda why: hits.setdefault((module.file, line, why), set()).add(module.root.crate["name"])

    for m in USE.finditer(source):
        if source.count("{", 0, m.start()) != source.count("}", 0, m.start()):
            continue
        leaves = []
        use_tree(m.group(2), [], leaves)
        public = (m.group(1) or "").strip()
        report = reporter(source.count("\n", 0, m.start()) + 1)
        for path, alias in leaves:
            path = path[:-1] if alias == "*" else path
            if len(path) < 2:
                continue
            JUDGED["import"] += 1
            vis = walk_path(module, path, report)
            if alias != "*" and vis is not None and (public == "pub" and vis != "pub" or public == "pub(crate)" and vis == ""):
                report(f"{public} use of {'::'.join(path)}, which is only {vis or 'private'}")
    for m in PATH.finditer(text):
        JUDGED["path"] += 1
        walk_path(module, [s.strip() for s in m.group(1).split("::")], reporter(text.count("\n", 0, m.start()) + 1))
    for m in CALL.finditer(text):
        path = [s.strip() for s in m.group(1).split("::") if s.strip()]
        name, at = m.group(2), m.end() - 1
        before = text[max(0, m.start() - 40) : m.start()]
        if DECLARING.search(before) or before.rstrip().endswith("::") or "Self" in path or not (name[0].isupper() or not path):
            continue
        report = reporter(text.count("\n", 0, m.start()) + 1)
        if m.group(3) == "{" and name[0].isupper():
            target = locate_path(module, path + [name], "structs")
            found = target and fields(text, at)
            if found:
                visibilities = field_visibilities(*target)
                for field in found[0]:
                    if field in visibilities:
                        JUDGED["field"] += 1
                        if not visible(visibilities[field], target[0], module):
                            report(f"field {field} of {name} is private ({visibilities[field] or 'private'})")
        if not path and name not in declared(module) and name not in module.uses and not re.search(r"\b(?:let|fn)\s+(?:mut\s+)?%s\b|[|(,]\s*%s\s*:" % (name, name), text):
            target = locate(module, name, "fns" if m.group(3) == "(" and not name[0].isupper() else "structs")
            if target:
                found = declared(target[0]).get(target[1])
                if found and not any(visible(v, target[0], module) for v, _ in found):
                    report(f"{name} is private ({found[0][0] or 'private'})")


hits = {}
for root in roots:
    for module in every(root):
        if module.file.startswith(NORM) and (not args or any(w in module.file for w in args)):
            visibility_judge(module, hits)
for (file, line, why), crates in sorted(hits.items()):
    print(f"{file[len(NORM) + 1:]}:{line} {why} [{', '.join(sorted(c.replace('semio-s-', '') for c in crates))}]")
print("judged " + ", ".join(f"{v} {k}s" for k, v in JUDGED.items()))
print("hits", len(hits))
