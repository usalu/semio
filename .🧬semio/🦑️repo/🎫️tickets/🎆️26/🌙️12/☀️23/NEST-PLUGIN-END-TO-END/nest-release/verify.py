"""Verify the assembled Nest release against its expected component source and binary."""
import gzip
import hashlib
import json
from html.parser import HTMLParser
from pathlib import Path
import subprocess
import sys
from urllib.parse import unquote, urljoin, urlsplit
from files import SHARED_TOP_LEVEL, from_build, shared_asset


class Route(HTMLParser):
    def __init__(self):
        super().__init__()
        self.base = ""
        self.assets = []
        self.entries = []
        self.links = []

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        if tag == "base":
            self.base = attributes.get("href", "")
        elif tag == "script" and attributes.get("type") == "module":
            if source := attributes.get("src"):
                self.entries.append(source)
                self.assets.append(source)
        elif tag == "link" and attributes.get("rel") in ("modulepreload", "stylesheet", "icon"):
            self.assets.append(attributes.get("href", ""))
        elif tag == "a":
            self.links.append(attributes.get("href", ""))
        elif tag == "img":
            self.assets.append(attributes.get("src", ""))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def owned_files(directory, use_build_filter=False):
    files = {}
    for path in directory.rglob("*"):
        name = path.relative_to(directory).as_posix()
        require(not path.is_symlink(), f"{name}: symlink is not an owned asset")
        if not path.is_file() or ".git" in path.relative_to(directory).parts or (use_build_filter and (path.name == ".DS_Store" or not from_build(name))):
            continue
        require(path.resolve().is_relative_to(directory), f"{name}: asset escapes its owner")
        with path.open("rb") as stream:
            digest = hashlib.sha256()
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
        files[name] = digest.hexdigest()
    return files


def verify_browser_builds(root, builds):
    (_, first), (_, second) = builds
    require(first != second and not first.is_relative_to(second) and not second.is_relative_to(first),
            "Nest 2D and 3D require separate managed browser outputs")
    shared = {}
    for mode, build in builds:
        require(build != root and not build.is_relative_to(root) and not root.is_relative_to(build),
                f"{mode}: use the independent managed browser output")
        source = owned_files(build, True)
        require(source, f"{mode}: no deployable files in managed output")
        for path, digest in source.items():
            if shared_asset(path):
                require(shared.setdefault(path, digest) == digest, f"{path}: shared browser builds disagree")
        expected = source
        actual = owned_files(root / mode)
        for name in ("index.html", "🧾️packed.json"):
            require(name in actual, f"{mode}: missing {name}")
            del actual[name]
        require(actual == expected, f"{mode}: route asset inventory or bytes differ from managed output")
        authored_entry = build / "index.html"
        staged_entry = root / mode / "index.html"
        require(not authored_entry.is_symlink() and authored_entry.is_file() and not staged_entry.is_symlink(),
                f"{mode}: browser entries must be owned files")
        import re
        page = authored_entry.read_text(encoding="utf-8")
        page, titles = re.subn(r"<title>.*?</title>", f"<title>semio · Nest {mode.upper()}</title>", page)
        page, bases = re.subn(r'(<meta charset="UTF-8" />)', rf'\1\n    <base href="/{mode}/" />', page)
        require(titles == bases == 1 and staged_entry.read_text(encoding="utf-8") == page,
                f"{mode}: browser entry differs from managed output")
    actual_shared = {}
    for name in SHARED_TOP_LEVEL:
        directory = root / name
        if directory.exists():
            require(directory.is_dir() and not directory.is_symlink(), f"{name}: invalid shared asset root")
            actual_shared.update({name + "/" + path: digest for path, digest in owned_files(directory).items()})
    require(actual_shared == shared, "Shared asset inventory or bytes differ from managed outputs")


def selected_cores(browser):
    require(browser["profile"] == "release", "Expected a release browser receipt")
    base = browser["transpile"]["key"]["tools"]["base"]
    rows = [row for row in browser["transpile"]["files"]
            if row["path"].startswith(base + ".core") and row["path"].endswith(".wasm")]
    raw = {row["path"]: row for row in rows}
    require(rows and len(raw) == len(rows), "Missing or duplicate transpiled core observations")
    require(all(Path(path).name == path and isinstance(row["bytes"], int) and row["bytes"] >= 0
                and len(row["sha256"]) == 64 for path, row in raw.items()), "Invalid transpiled core observation")
    optimized = browser["optimized"]
    mode = browser["optimization"]
    require(mode in ("applied", "omitted"), "Unknown optimization mode")
    require(mode != "omitted" or not optimized, "Omitted optimization has output records")
    selected = dict(raw)
    seen = set()
    for item in optimized:
        core, observation = item["core"], item["observation"]
        require(core in raw and core not in seen, "Unknown or duplicate optimized core")
        seen.add(core)
        require(observation["key"]["inputs"]["core"] == raw[core]["sha256"],
                "Optimizer input differs from transpiled core")
        files = observation["files"]
        require(len(files) == 1 and files[0]["path"] == "core.wasm", "Invalid optimizer output")
        record = files[0]
        require(isinstance(record["bytes"], int) and record["bytes"] >= 0 and len(record["sha256"]) == 64,
                "Invalid optimized core observation")
        selected[core] = record
    require(mode != "applied" or seen == raw.keys(), "Optimized cores do not cover the transpiled WebAssembly")
    return selected


def verify_published_cores(plugin, selected):
    require({path.name for path in plugin.glob("*.wasm.gz.bin")} == {f"{core}.gz.bin" for core in selected},
            "Published WebAssembly does not match the selected core inventory")
    for core, record in selected.items():
        with gzip.open(plugin / f"{core}.gz.bin", "rb") as stream:
            header = stream.read(8)
            require(header == b"\x00asm\x01\x00\x00\x00", "Invalid published WebAssembly header")
            length = len(header)
            digest = hashlib.sha256(header)
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                length += len(block)
                require(length <= record["bytes"], "Published WebAssembly exceeds its declared size")
                digest.update(block)
        require(length == record["bytes"] and digest.hexdigest() == record["sha256"],
                "Published WebAssembly differs from its selected core receipt")


def verify_native_cores(transpiled, results, variants=("nest2d", "nest3d")):
    for variant, result in zip(variants, results):
        require(result["version"] == 1 and result["variant"] == variant
                and result["owner"] == f"os-dev:local-site-candidate:{variant}:react",
                f"{variant}: native release result belongs to another candidate")
        rows = [core for core in result["nativeCores"] if core["pluginId"] == "nest"]
        actual = {core["file"]: (core["bytes"], core["sha256"]) for core in rows}
        require(actual and len(actual) == len(rows) and actual == transpiled,
                f"{variant}: native core observations differ from the transpiled WebAssembly")


def verify(root, source_digest, component_digest, two, three, native_results):
    require((root / ".nojekyll").is_file(), "Missing Pages configuration")
    require((root / "CNAME").read_text().strip() == "nest.semio-tech.com", "Unexpected Pages domain")
    for mode in ("", "2d", "3d"):
        require(json.loads((root / mode / "🧾️packed.json").read_text(encoding="utf-8"))
                == {"schema": "semio.web.packed-files/v1", "files": []},
                f"{mode}: static Pages must declare direct core delivery")
    for mode in ("", "2d", "3d"):
        route = Route()
        route.feed((root / mode / "index.html").read_text(encoding="utf-8"))
        if mode:
            require(route.base == f"/{mode}/" and route.entries, f"{mode}: missing route base or module entry")
        else:
            require({"/2d/", "/3d/"}.issubset(route.links), "Landing page lacks both editor routes")
        for asset in route.assets:
            url = urlsplit(urljoin("https://nest.semio-tech.com/" + (mode + "/" if mode else ""), asset))
            if url.netloc != "nest.semio-tech.com" and asset not in route.entries:
                continue
            path = (root / unquote(url.path).lstrip("/")).resolve()
            require(url.netloc == "nest.semio-tech.com" and path.is_relative_to(root) and path.is_file(),
                    f"{mode or 'landing'}: unresolved local resource")

    allowed = {".git", "README.md", ".nojekyll", "CNAME", "index.html", "404.html", "🧾️packed.json", "nest-previews", "2d", "3d", *SHARED_TOP_LEVEL}
    for path in root.iterdir():
        require(path.name in allowed and not path.is_symlink(), f"Unexpected or linked root entry: {path.name}")
    verify_browser_builds(root, (("2d", two), ("3d", three)))

    require(len(native_results) == 2, "Both native browser release results are required")
    for mode, result in zip(("2d", "3d"), native_results):
        plugin = root / mode / "🔌️plugin-modules" / "🪺️nest"
        raw = (plugin / "🧾️receipt.json").read_bytes()
        component = json.loads(raw)
        browser = json.loads((plugin / "🧾️transpile.json").read_bytes())
        require(component["schema"] == "semio.plugin.component-receipt/v1"
                and component["pluginId"] == "nest" and component["target"] == "wasm32-wasip2"
                and component["profile"] == browser["profile"] == "release", "Unexpected release receipt")
        require(component["sourceTreeDigest"] == source_digest, "Release source differs from the accepted component closure")
        require(component["wasmSha256"] == component_digest, "Release WebAssembly differs from the accepted component")
        require(hashlib.sha256(raw).hexdigest() == browser["componentReceiptSha256"]
                and component["wasmSha256"] == browser["rawComponentSha256"], "Component and browser receipts differ")
    
        selected = selected_cores(browser)
        verify_native_cores({path: (row["bytes"], row["sha256"]) for path, row in selected.items()}, (result,), ("nest" + mode,))
        verify_published_cores(plugin, selected)
    return len(selected)


if __name__ == "__main__":
    if len(sys.argv) != 8:
        sys.exit("Usage: verify.py SITE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D NATIVE_RESULT_2D NATIVE_RESULT_3D")
    try:
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(Path(__file__).with_name("candidate-binding.mjs")), sys.argv[4], sys.argv[5], sys.argv[6], sys.argv[7]], check=True)
        native_results = tuple(json.loads(Path(path).read_text(encoding="utf-8")) for path in sys.argv[6:])
        count = verify(Path(sys.argv[1]).resolve(), sys.argv[2], sys.argv[3], Path(sys.argv[4]).resolve(), Path(sys.argv[5]).resolve(), native_results)
    except (OSError, EOFError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"Invalid Nest release: {error}")
    print(f"Verified both Nest routes and {count} published WebAssembly cores.")
