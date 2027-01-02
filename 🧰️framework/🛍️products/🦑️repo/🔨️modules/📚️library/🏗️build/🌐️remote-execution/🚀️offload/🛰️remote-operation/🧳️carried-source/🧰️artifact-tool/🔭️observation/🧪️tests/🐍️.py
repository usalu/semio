"""🐍️ The independent model of a compile's observation, without any code of the repository. It says which reports of Cargo are refused and why, which digest the sources of the made-up build have in any folder, and, for a build that lies on this disk, both digests. Usage: python3 🐍️.py [--check] | --digests < request.json"""
import hashlib, json, pathlib, sys

NAMES = ["Cargo.toml", "Cargo.lock", ".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def inside(root, path):
    return path.startswith(root.rstrip("/") + "/")


def rows(entries):
    ordered = sorted(entries, key=lambda row: "\0".join("" if value is None else value for value in row).encode())
    return sha(json.dumps(ordered, ensure_ascii=False, separators=(",", ":")).encode())


def merkle(nodes):
    if len(nodes) == 1:
        return hashlib.sha256(b"\0" + nodes[0]).digest()
    split = 1
    while split * 2 < len(nodes):
        split *= 2
    return hashlib.sha256(b"\1" + merkle(nodes[:split]) + merkle(nodes[split:])).digest()


def probes(build):
    """Every configuration file Cargo looks for: beside and above the folder it starts in and every manifest that is no registry package."""
    manifests = {build["manifest"], *(unit["manifest"] for unit in build["units"])}
    folders = {build["cwd"]} | {path.rsplit("/", 1)[0] for path in manifests if not inside(build["cargoHome"] + "/registry/src", path)}
    found = manifests | {f"{build['cargoHome']}/{name}" for name in ("config.toml", "config")}
    for folder in folders:
        while True:
            found |= {f"{folder}/{name}" for name in NAMES}
            if not folder:
                break
            folder = folder.rsplit("/", 1)[0]
    return sorted(found)


def digests(build, digest):
    places = [("$BUILD", build["build"]), ("$CARGO_HOME", build["cargoHome"]), ("$REPO", build["repository"]), ("$HOME", build["home"])]

    def plain(path):
        return next((name + path[len(root):] for name, root in places if inside(root, path)), path)

    def source(path):
        return path[len(build["repository"]) + 1:] if inside(build["repository"], path) and not inside(build["build"], path) and not inside(build["cargoHome"], path) else None

    sources, leaves = {}, []
    for unit in build["units"]:
        for path in unit["inputs"]:
            if source(path):
                sources[source(path)] = digest(path)
        leaves.append(rows([["input", plain(path), "file", digest(path)] for path in unit["inputs"]] + [["artifact", plain(path), digest(path)] for path in unit["artifacts"]]))
    for path in build["captures"]:
        leaves.append(rows([["capture", plain(path), digest(path)]]))
    looked = probes(build)
    for path in looked:
        if source(path):
            sources[source(path)] = digest(path)
    leaves.append(rows([["invocation", plain(path), digest(path) or ""] for path in looked]))
    return {"sourceTreeDigest": rows([[path, value] for path, value in sources.items()]), "provenanceSha256": merkle([bytes.fromhex(leaf) for leaf in sorted(leaves)]).hex()}


def on_disk(path):
    file = pathlib.Path(path)
    return sha(file.read_bytes()) if file.is_file() else None


TREE = {
    "Cargo.toml": "[workspace]\n",
    "rust-toolchain.toml": "[toolchain]\n",
    "hub/Cargo.toml": "[workspace]\nmembers = [\"a\"]\n",
    "hub/Cargo.lock": "version = 4\n",
    "hub/a/Cargo.toml": "[package]\nname = \"semio-a\"\n",
    "hub/a/lib.rs": "mod ünit;\n",
    "hub/a/ünit.rs": "pub fn a() {}\n",
    "lib/b/Cargo.toml": "[package]\nname = \"semio-b\"\n",
    "lib/b/build.rs": "fn main() {}\n",
    "lib/b/lib.rs": "pub mod more;\n",
    "lib/b/more.rs": "pub fn b() {}\n",
}
REGISTRY = {"dep-1.0.0/Cargo.toml": "[package]\nname = \"dep\"\n", "dep-1.0.0/src/lib.rs": "pub fn dep() {}\n"}
UNITS = [
    {"package": "dep", "registry": True, "manifest": "dep-1.0.0/Cargo.toml", "kind": "lib", "host": False, "sources": ["dep-1.0.0/src/lib.rs"]},
    {"package": "semio-b", "registry": False, "manifest": "lib/b/Cargo.toml", "kind": "custom-build", "host": True, "sources": ["lib/b/build.rs"]},
    {"package": "semio-b", "registry": False, "manifest": "lib/b/Cargo.toml", "kind": "lib", "host": False, "sources": ["lib/b/lib.rs", "lib/b/more.rs"]},
    {"package": "semio-a", "registry": False, "manifest": "hub/a/Cargo.toml", "kind": "cdylib", "host": False, "sources": ["hub/a/lib.rs", "hub/a/ünit.rs"]},
]
CASES = [
    {"name": "every unit was compiled here", "change": {}},
    {"name": "every unit but the component was restored", "change": {"restored": True}},
    {"name": "Cargo found every unit up to date", "change": {"fresh": True}},
    {"name": "the report breaks off", "change": {"end": None}},
    {"name": "the build did not succeed", "change": {"end": False}},
    {"name": "a line of the report is torn", "change": {"torn": True}},
    {"name": "a build script has no run", "change": {"ran": False}},
    {"name": "a restored unit has no source list", "change": {"restored": True, "listless": "semio-b"}},
    {"name": "a source of a compiled unit is gone", "change": {"gone": "lib/b/more.rs"}},
    {"name": "a source of a restored unit that names whole paths is gone", "change": {"restored": True, "whole": True, "gone": "lib/b/more.rs"}},
    {"name": "an output lies in another lane", "change": {"elsewhere": True}},
    {"name": "a registry package lies in another Cargo home", "change": {"homeless": True}},
    {"name": "the tool reads another file", "change": {"other": True}},
    {"name": "the time is over", "change": {"late": True}},
]


def refusal(change):
    """Why the observation is refused: first the report as text, then the places, then what the sources say."""
    if change.get("torn"):
        return "messageLine"
    if change.get("end", True) is not True:
        return "messagesEnd"
    if change.get("ran") is False:
        return "buildScript"
    if change.get("elsewhere") or change.get("homeless"):
        return "place"
    if change.get("late"):
        return "time"
    if change.get("listless"):
        return "sources"
    if change.get("gone"):
        return "input" if change.get("whole") else "sources"
    return "changed" if change.get("other") else None


def counts(change):
    fresh = len(UNITS) if change.get("fresh") else 0
    return {"units": len(UNITS), "fresh": fresh, "started": len(UNITS) - fresh, "buildScriptRuns": 1}


def virtual():
    crate = lambda unit, path: f"/h/registry/src/index/{path}" if unit["registry"] else f"/t/{path}"
    files = {f"/t/{path}": text for path, text in TREE.items()}
    build = {"repository": "/t", "build": "/s", "cargoHome": "/h", "home": "/nobody", "cwd": "/t", "manifest": "/t/hub/Cargo.toml", "captures": [], "units": [{"manifest": crate(unit, unit["manifest"]), "inputs": [crate(unit, path) for path in unit["sources"]], "artifacts": []} for unit in UNITS]}
    return digests(build, lambda path: sha(files[path].encode()) if path in files else None)["sourceTreeDigest"]


if "--digests" in sys.argv:
    print(json.dumps(digests(json.loads(sys.stdin.buffer.read()), on_disk)))
    sys.exit(0)
document = {"tree": TREE, "registry": REGISTRY, "units": UNITS, "sourceTreeDigest": virtual(), "cases": [{**case, "refusal": refusal(case["change"]), "observed": counts(case["change"])} for case in CASES]}
rendered = json.dumps(document, ensure_ascii=False, separators=(",", ":")) + "\n"
target = pathlib.Path(__file__).resolve().parent / "🔣️.json"
if "--check" in sys.argv:
    sys.exit(0 if target.read_text("utf8") == rendered else 1)
target.write_text(rendered, "utf8")
