# 🧮 Nx-only closure of the root bun.lock: packages reachable only through Nx seeds
import json, re, sys

LOCK = sys.argv[1] if len(sys.argv) > 1 else "bun.lock"
NX_RE = re.compile(r"^(nx|@nx/.+|@nxlv/.+)$")


def load_jsonc(text):
    out, i, n, in_str = [], 0, len(text), False
    while i < n:
        c = text[i]
        if in_str:
            out.append(c)
            if c == "\\":
                out.append(text[i + 1]); i += 2; continue
            if c == '"':
                in_str = False
        elif c == '"':
            in_str = True; out.append(c)
        elif c == ",":
            j = i + 1
            while j < n and text[j] in " \t\r\n":
                j += 1
            if j < n and text[j] in "]}":
                pass
            else:
                out.append(c)
        else:
            out.append(c)
        i += 1
    return json.loads("".join(out))


def parent_of(key):
    segs = key.split("/")
    name_len = 2 if key.startswith("@") else 1
    return "/".join(segs[:-1]) if len(segs) > name_len else ""


def resolve(parent, dep, packages):
    k = parent
    while True:
        cand = f"{k}/{dep}" if k else dep
        if cand in packages:
            return cand
        if not k:
            return None
        k = parent_of(k)


def deps_of(entry_deps):
    out = {}
    for sec in ("dependencies", "optionalDependencies", "peerDependencies"):
        out.update(entry_deps.get(sec, {}))
    return out


def closure(lock, drop_nx):
    """Keys of all lock packages reachable from the workspace roots; drop_nx removes Nx seeds and edges."""
    packages, workspaces = lock["packages"], lock["workspaces"]
    seen, stack = set(), []

    def push_node(key):
        if key not in seen:
            seen.add(key); stack.append(key)

    def ws_deps(path):
        out = {}
        for sec in ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies"):
            out.update(workspaces.get(path, {}).get(sec, {}))
        return {n: v for n, v in out.items() if not (drop_nx and NX_RE.match(n))}

    for path in workspaces:
        for name in ws_deps(path):
            k = resolve("", name, packages)
            if k is not None:
                push_node(k)
    while stack:
        key = stack.pop()
        val = packages[key]
        first = val[0] if isinstance(val, list) else ""
        if "@workspace:" in first:
            deps = ws_deps(first.split("@workspace:", 1)[1])
        else:
            meta = val[2] if isinstance(val, list) and len(val) > 2 and isinstance(val[2], dict) else {}
            deps = {n: v for n, v in deps_of(meta).items() if not (drop_nx and NX_RE.match(n))}
        for name in deps:
            k = resolve(key, name, packages)
            if k is not None:
                push_node(k)
    return seen


def main():
    with open(LOCK, encoding="utf-8") as f:
        lock = load_jsonc(f.read())
    packages = lock["packages"]
    with_nx = closure(lock, drop_nx=False)
    without_nx = closure(lock, drop_nx=True)
    only = sorted(with_nx - without_nx)
    print(f"lock packages total: {len(packages)}")
    print(f"reachable with nx: {len(with_nx)}; without nx seeds: {len(without_nx)}")
    print(f"nx-only (removable from root lock): {len(only)}")
    for k in only:
        v = packages[k][0] if isinstance(packages[k], list) else "?"
        print(f"  {k}\t{v}")


if __name__ == "__main__":
    main()
