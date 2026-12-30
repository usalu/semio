#!/usr/bin/env python3
"""✂️ Reads crates that were just split for the faults moving code makes; reuses the readers of `stack-a-read-check.py`.

Usage (repository root): python3 -I split-read-check.py CRATE... ; the first crate of each `new+new:old` group is checked against the last.
Groups are written `a,b,c:original`. Heuristic and read-only; every finding needs a reader.
"""
import os, re, sys

source = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "stack-a-read-check.py"), encoding="utf-8").read()
exec(source.split("log = open(sys.argv[1]")[0])

prelude = set("Self Some None Ok Err Box Vec String Option Result Default Clone Copy Debug PartialEq Eq Hash PartialOrd Ord Send Sync Sized Fn FnMut FnOnce Drop Iterator IntoIterator From Into TryFrom TryInto AsRef AsMut Extend ToString ToOwned DoubleEndedIterator ExactSizeIterator Unpin FromIterator".split())

def imported(code):
    names, globs = set(), []
    for statement in re.findall(r"\buse\s+([^;]+);", code):
        names.update(re.findall(r"(\w+)\s*(?=[,}]|$)", statement.strip()))
        names.update(re.findall(r"\bas\s+(\w+)", statement))
        globs += re.findall(r"((?:\w+::)+)\*", statement)
    return names, globs

def border(new, old):
    out = []
    deps = dependencies(manifests[new][1])
    own, other = sources(new), sources(old)
    mine = "\n".join(c for _, c in own)
    theirs = "\n".join(c for _, c in other)
    shared = {f for f, _ in own} & {f for f, _ in other}
    out += [(new, f, 0, "compiled by both " + new + " and " + old) for f in sorted(shared)]
    local = set(re.findall(r"\b(?:struct|enum|union|trait|type|const|static|fn|mod)\s+(\w+)", mine)) | set(re.findall(r"macro_rules!\s*(\w+)", mine))
    for file, code in own:
        where = os.path.relpath(file, root)
        names, globs = imported(code)
        if any(g.startswith(("super::", "crate::")) for g in globs):
            for f, c in own:
                if os.path.dirname(file).startswith(os.path.dirname(f)) or f == own[0][0]:
                    n, g = imported(c); names |= n; globs += g
        for glob in globs:
            head = glob.split("::")[0]
            if head in deps and deps[head] in manifests:
                names |= declared(deps[head])
        generics = set()
        for group in re.findall(r"(?:fn \w+|impl|struct \w+|enum \w+|trait \w+|type \w+)\s*<([^>(){]*)>", code):
            generics |= set(re.findall(r"(?:^|,)\s*(?:const\s+)?(\w+)", group))
        body = re.sub(r"\buse\s+[^;]+;|#!?\[[^\]]*\]", " ", code)
        for match in re.finditer(r"(?<![\w:.'$])([A-Z]\w*[a-z]\w*)\b(?!\s*(?::(?!:)|=(?!=)))", body):
            name = match.group(1)
            if name in names or name in local or name in prelude or name in generics:
                continue
            if re.search(r"\b(?:struct|enum|trait|type)\s+%s\b|\b%s\b" % (name, name), theirs) is None:
                continue
            before = body[:match.start()].rstrip()
            if before.endswith(("{", ",", "|", "(")) and re.search(r"\benum\b[^}]*$", before[-400:]):
                continue
            out.append((new, where, 0, "not imported: " + name))
        for match in re.finditer(r"(?m)^\s*impl(?:<[^>]*>)?\s+([A-Z]\w*)(?:<[^>{]*>)?\s*(?:where[^{]*)?\{", code):
            if match.group(1) not in local:
                out.append((new, where, 0, "inherent impl of a foreign type: " + match.group(1)))
        for match in re.finditer(r"(?m)^\s*impl(?:<[^>]*>)?\s+([\w:]+)(?:<[^{]*?>)?\s+for\s+([A-Z]\w*)\b", code):
            trait, kind = match.group(1).split("::")[-1], match.group(2)
            if trait not in local and kind not in local and kind not in generics:
                out.append((new, where, 0, f"foreign trait {trait} for foreign type {kind}"))
    for label, user, userfiles, owner in ((new, mine, own, theirs), (old, theirs, other, mine)):
        have = set(re.findall(r"\bfn\s+(\w+)", user))
        hidden = set(re.findall(r"(?m)^\s*(?:pub\((?:crate|super|in [^)]*)\)\s+)?(?:const\s+|unsafe\s+|async\s+)?fn\s+(\w+)", owner))
        shown = set(re.findall(r"\bpub\s+(?:const\s+|unsafe\s+|async\s+)?fn\s+(\w+)", owner))
        traits = set()
        for block in re.findall(r"(?:\btrait\s+\w+|\bimpl\b[^{;]*\bfor\b)[^{;]*\{(.*?)\n\s*\}", owner, re.S):
            traits |= set(re.findall(r"\bfn\s+(\w+)", block))
        closed = hidden - shown - traits - have
        fields = set(re.findall(r"(?m)^\s*(?:pub\((?:crate|super)\)\s+)?([a-z_]\w*)\s*:\s*[A-Z&(\[]", "\n".join(re.findall(r"\bstruct\s+\w+[^{;(]*\{(.*?)\n\}", owner, re.S))))
        open_fields = set(re.findall(r"\b([a-z_]\w*)\s*:", user)) | set(re.findall(r"\bpub\s+([a-z_]\w*)\s*:", owner))
        for file, code in userfiles:
            where = os.path.relpath(file, root)
            for name in sorted(closed & set(re.findall(r"(?:\.|::)([a-z_]\w*)\s*(?:::<[^>]*>)?\(", code))):
                out.append((label, where, 0, "calls a non-public fn of the other side: " + name))
            for name in sorted((fields - open_fields) & set(re.findall(r"\.([a-z_]\w*)\b(?!\s*[(:])", code))):
                out.append((label, where, 0, "reads a non-public field of the other side: " + name))
    for file, _ in own:
        raw = open(file, encoding="utf-8").read()
        for target in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"|#\[path\s*=\s*"([^"]+)"\]', raw):
            path = target[0] or target[1]
            if path != "." and not os.path.exists(os.path.join(os.path.dirname(file), path)):
                out.append((new, os.path.relpath(file, root), 0, "missing include or path: " + path))
        if "$crate" in raw:
            out.append((new, os.path.relpath(file, root), 0, "macro with $crate"))
    return out

seen = set()
for group in sys.argv[1:]:
    news, old = group.split(":")
    for new in news.split(","):
        if new not in manifests or old not in manifests:
            print("ABSENT", new, old); continue
        found = border(new, old) + [(new, f, l, t) for f, l, t in check(new)] + [(old, f, l, t) for f, l, t in check(old)]
        for crate, where, line, text in found:
            if (crate, where, text) not in seen:
                seen.add((crate, where, text)); print(f"{crate}\t{text}\t{where}")
