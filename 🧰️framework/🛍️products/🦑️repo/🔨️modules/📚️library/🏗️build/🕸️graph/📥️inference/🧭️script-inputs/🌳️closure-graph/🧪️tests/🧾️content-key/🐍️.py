import hashlib, json, os, re, sys

def resolve(root, directory, target):
    base = os.path.normpath(os.path.join(directory, target))
    for candidate in (base, base + ".ts"):
        if os.path.isfile(os.path.join(root, candidate)):
            return candidate
    raise ValueError("unresolved " + target)

def walk(root, entry):
    seen, stack = {}, [entry]
    while stack:
        name = stack.pop()
        if name in seen:
            continue
        data = open(os.path.join(root, name), "rb").read()
        seen[name] = hashlib.sha256(data).hexdigest()
        for target in re.findall(r'import\s+"(\./[^"]+)"', data.decode("utf-8")):
            stack.append(resolve(root, os.path.dirname(name), target))
    files = sorted([["{workspaceRoot}/" + name, sha] for name, sha in seen.items()])
    wanted = set()
    for name in seen:
        directory, base = os.path.split(name)
        wanted.add((directory, base.split(".")[0]))
    lookups = []
    for directory, stem in sorted(wanted):
        names = sorted(n for n in os.listdir(os.path.join(root, directory)) if n == stem or n.startswith(stem + "."))
        lookups.append([directory, stem, names])
    return {"files": files, "lookups": lookups}

request = json.load(sys.stdin)
print(json.dumps(walk(request["root"], request["entry"])))
