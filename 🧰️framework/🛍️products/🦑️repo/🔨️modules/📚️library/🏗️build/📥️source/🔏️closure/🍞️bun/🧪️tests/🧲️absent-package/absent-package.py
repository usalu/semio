import json, os, sys

def resolvable(root, name):
    directory = os.path.join(root, "node_modules", name)
    manifest = os.path.join(directory, "package.json")
    if not os.path.isfile(manifest):
        return False
    main = json.load(open(manifest, encoding="utf8")).get("main", "index.js")
    return os.path.isfile(os.path.join(directory, main))

LAYOUTS = {
    "none": lambda d: None,
    "empty": lambda d: os.makedirs(d),
    "main-missing": lambda d: (os.makedirs(d), open(os.path.join(d, "package.json"), "w").write('{"name":"semio-fixture-absent","version":"1.0.0","main":"lib/x.js"}')),
    "complete": lambda d: (os.makedirs(d), open(os.path.join(d, "package.json"), "w").write('{"name":"semio-fixture-absent","version":"1.0.0","main":"x.js"}'), open(os.path.join(d, "x.js"), "w").write("module.exports=1;")),
}

if __name__ == "__main__":
    out = []
    for row in json.load(open(sys.argv[1], encoding="utf8")):
        root = os.path.join(sys.argv[2], row["id"])
        os.makedirs(root)
        LAYOUTS[row["layout"]](os.path.join(root, "node_modules", "semio-fixture-absent"))
        out.append(resolvable(root, "semio-fixture-absent"))
    print(json.dumps(out))
