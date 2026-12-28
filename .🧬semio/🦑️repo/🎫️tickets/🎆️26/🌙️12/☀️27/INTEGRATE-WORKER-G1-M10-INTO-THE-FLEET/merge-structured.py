"""🧩️ Resolves conflicted lock files and JSON registries of a merge-clashes.py folder as sets of entries (three-way per package or per JSON key) instead of lines; prefers the head where both sides changed one entry and reports it. Usage: merge-structured.py <folder>."""
import json, os, re, sys
folder = sys.argv[1]
read = lambda kind, path: open(os.path.join(folder, kind, path), encoding="utf8", newline="").read()
def pick(base, local, head, notes, where):
    if local == base: return head
    if head == base or local == head: return local
    if isinstance(local, dict) and isinstance(head, dict): return merge(base if isinstance(base, dict) else {}, local, head, notes, where)
    if isinstance(local, list) and isinstance(head, list):
        old = base if isinstance(base, list) else []
        gone = [entry for entry in old if entry not in local]
        added = [entry for entry in local if entry not in old and entry not in head]
        return [entry for entry in head if entry not in gone] + added
    notes.append(where); return head
def merge(base, local, head, notes, where=""):
    absent, out = object(), {}
    for key in list(head) + [key for key in local if key not in head]:
        value = pick(base.get(key, absent), local.get(key, absent), head.get(key, absent), notes, f"{where}/{key}")
        if value is not absent: out[key] = value
    return out
def lock(text):
    header, *blocks = text.split("[[package]]\n")
    packages = {}
    for block in blocks:
        name, version, source = (re.search(rf'^{field} = "([^"]+)"', block, re.M) for field in ("name", "version", "source"))
        packages[(name[1], version[1], source[1] if source else "")] = block.rstrip("\n")
    return header, packages
def dependencies(block):
    found = re.search(r"^dependencies = \[\n(.*?)^\]", block, re.M | re.S)
    return re.findall(r'^ "([^"]+)",', found[1], re.M) if found else []
def with_dependencies(block, names):
    body = re.sub(r"\n?^dependencies = \[\n.*?^\]", "", block, flags=re.M | re.S).rstrip("\n")
    return body + ("\ndependencies = [\n" + "".join(f' "{name}",\n' for name in sorted(names)) + "]" if names else "")
def lock_merge(path, notes):
    (_, base), (_, local), (header, head) = (lock(read(kind, path)) for kind in ("base", "local", "head"))
    out, removed = {}, []
    for key in {*local, *head}:
        b, l, h = base.get(key), local.get(key), head.get(key)
        if l == b: value = h
        elif h == b or l == h: value = l
        elif l is None or h is None: removed.append((key, l or h)); continue
        else:
            old, mine, theirs = (set(dependencies(block or "")) for block in (b, l, h))
            value = with_dependencies(h, (theirs - (old - mine)) | (mine - old))
        if value is not None: out[key] = value
    while True:
        used = {dependency.split()[0] for block in out.values() for dependency in dependencies(block)} - {key[0] for key in out}
        back = [(key, block) for key, block in removed if key[0] in used and key not in out]
        if not back: break
        out.update(back); notes.extend(f"kept {key[0]}" for key, _ in back)
    names = {key[0] for key in out}
    for key, block in out.items():
        for dependency in dependencies(block):
            if dependency.split()[0] not in names: notes.append(f"DANGLING {key[0]} -> {dependency}")
    order = sorted(out, key=lambda key: (key[0], [int(part) if part.isdigit() else -1 for part in re.split(r"[.+-]", key[1])], key[2]))
    return header + "\n\n".join("[[package]]\n" + out[key] for key in order) + "\n"
for line in open(os.path.join(folder, "verdicts.jsonl")):
    row = json.loads(line); path = row["path"]
    if row["verdict"] != "conflict": continue
    notes = []
    if path.endswith("compile-health.json") or path.endswith("first-errors.md"): text = read("head", path); notes.append("generated: head")
    elif path.endswith("Cargo.lock"): text = lock_merge(path, notes)
    elif path.endswith(("build-owners.json", "ticket.json", "launch.json")):
        head = read("head", path); value = json.loads(head)
        try: base, local = (json.loads(read(kind, path)) for kind in ("base", "local"))
        except ValueError: base, local = value, value; notes.append("generated ticket without a base: head")
        indent = re.search(r"\n([ \t]+)", head); text = json.dumps(merge(base, local, value, notes), ensure_ascii=False, indent=indent[1] if indent else None, separators=(",", ": ") if indent else (",", ":")) + ("\n" if head.endswith("\n") else "")
    else: continue
    goal = os.path.join(folder, "merged", path); os.makedirs(os.path.dirname(goal), exist_ok=True)
    open(goal, "w", encoding="utf8", newline="").write(text)
    print(len(notes), path[-110:], notes[:6])
