"""🐍 Independent oracle of the host-guest contract paths, subjects and identity: reads the vectors and the contract constants on stdin, prints the verdicts as JSON."""
import hashlib, json, re, sys

data = json.load(sys.stdin)
contract = data["contract"]
pattern = re.compile(contract["contractPathPattern"])

def is_contract(path):
    return any(path.startswith(root) for root in contract["contractRoots"]) and pattern.search(path) is not None

def identity(files):
    rows = [[path, hashlib.sha256(text.encode("utf-8")).hexdigest()] for path, text in files.items() if is_contract(path)]
    rows.sort(key=lambda row: "\0".join(row).encode("utf-8"))
    return hashlib.sha256(json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")).hexdigest()

vectors = data["vectors"]
paths = sorted(path for path in vectors["subjects"]["input"] if is_contract(path))
tree = vectors["identity"]["files"]
edited = {name: identity({**tree, **{path: text for path, text in edit.items()}}) for name, edit in vectors["identity"]["edits"].items()}
print(json.dumps({"paths": [is_contract(row["path"]) for row in vectors["paths"]], "subjects": {"count": len(paths), "paths": paths[:contract["maximumSubjects"]]}, "identity": {"base": identity(tree), "edits": edited}}, ensure_ascii=False))
