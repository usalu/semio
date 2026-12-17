import json, os, re, sys


def oracle(root, contract):
    root = os.path.abspath(root)
    modules = os.path.join(root, contract["linkDirectory"])
    try:
        os.lstat(modules)
        lock = open(os.path.join(root, contract["lockFile"]), encoding="utf8").read()
    except OSError:
        return {"status": "cold", "targets": 0, "foreign": 0, "packages": {}, "plan": []}
    confined = os.path.join(root, *contract["linkRoot"])

    def members(directory):
        try:
            listed = json.load(open(os.path.join(directory, contract["manifestFile"]), encoding="utf8")).get("workspaces")
        except (OSError, ValueError):
            return []
        return [e for e in listed if isinstance(e, str) and not re.search(r"[*?{}\[\]!]", e)] if isinstance(listed, list) else []

    def scopes():
        found = [root]

        def walk(directory, depth):
            if depth >= contract["scopeDepth"]:
                return
            try:
                names = sorted(os.listdir(directory))
            except OSError:
                return
            for name in names:
                child = os.path.join(directory, name)
                if name.startswith(".") or name == contract["linkDirectory"] or os.path.islink(child) or not os.path.isdir(child):
                    continue
                if os.path.exists(os.path.join(child, contract["lockFile"])) and os.path.exists(os.path.join(child, contract["manifestFile"])):
                    found.append(child)
                walk(child, depth + 1)

        walk(root, 0)
        return found

    packages = {}
    for name in contract["keyPackages"]:
        hit = re.search(r'^ {4}"' + re.escape(name) + r'": \[\s*"' + re.escape(name) + r'@([^"]+)"', lock, re.M)
        try:
            installed = json.load(open(os.path.join(modules, name, contract["manifestFile"]), encoding="utf8")).get("version")
        except (OSError, ValueError):
            installed = None
        packages[name] = "unlocked" if hit is None else "missing" if installed is None else "ok" if installed == hit.group(1) else "version"
    broken = any(state in ("missing", "version") for state in packages.values())
    targets = foreign = 0
    damaged = False
    for scope in scopes():
        own = scope == root
        if not own and not os.path.lexists(os.path.join(scope, contract["linkDirectory"])):
            continue
        missing = 0
        for member in [scope] + [os.path.join(scope, m) for m in members(scope)]:
            link = os.path.join(member, contract["linkDirectory"])
            if not os.path.islink(link):
                continue
            target = os.path.normpath(os.path.join(member, os.readlink(link)))
            inside = os.path.relpath(target, confined)
            if inside == "." or inside.startswith("..") or os.path.isabs(inside):
                foreign += 1
            elif not os.path.exists(target):
                missing += 1
        targets += missing
        damaged = damaged or missing > 0 or (own and broken)
    plan = [name + "@" + re.search(r'^ {4}"' + re.escape(name) + r'": \[\s*"' + re.escape(name) + r'@([^"]+)"', lock, re.M).group(1) for name in contract["keyPackages"] if packages[name] != "unlocked"] if broken else []
    return {"status": "damaged" if damaged else "ok", "targets": targets, "foreign": foreign, "packages": packages, "plan": plan}


if __name__ == "__main__":
    print(json.dumps(oracle(sys.argv[1], json.load(open(sys.argv[2], encoding="utf8")))))
