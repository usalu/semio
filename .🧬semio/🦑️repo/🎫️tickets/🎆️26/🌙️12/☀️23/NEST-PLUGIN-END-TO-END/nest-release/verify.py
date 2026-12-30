"""Verify the assembled Nest release against its expected component source and binary."""
import gzip
import hashlib
import json
from html.parser import HTMLParser
from pathlib import Path
import sys
from urllib.parse import unquote, urljoin, urlsplit
from files import from_build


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


def browser_files(directory, use_build_filter):
    files = {}
    for path in directory.rglob("*"):
        if path.suffix not in {".js", ".mjs", ".cjs", ".css"} or not path.is_file():
            continue
        name = path.relative_to(directory).as_posix()
        if ".git" in path.relative_to(directory).parts or (use_build_filter and not from_build(name)):
            continue
        require(not path.is_symlink() and path.resolve().is_relative_to(directory),
                f"{name}: browser asset is not an owned file")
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
    expected = {}
    for mode, build in builds:
        require(build != root and not build.is_relative_to(root) and not root.is_relative_to(build),
                f"{mode}: use the independent managed browser output")
        browser = browser_files(build, True)
        require(browser, f"{mode}: no browser assets in the managed output")
        for path, digest in browser.items():
            require(expected.setdefault(path, digest) == digest, f"{path}: managed browser builds disagree")
        authored_entry = build / "index.html"
        staged_entry = root / mode / "index.html"
        require(not authored_entry.is_symlink() and not staged_entry.is_symlink() and staged_entry.resolve().is_relative_to(root),
                f"{mode}: browser entries must be owned files")
        authored = Route()
        authored.feed(authored_entry.read_text(encoding="utf-8"))
        staged = Route()
        staged.feed(staged_entry.read_text(encoding="utf-8"))
        require(authored.entries and staged.entries == authored.entries and staged.assets == authored.assets,
                f"{mode}: browser entries differ from the managed output")

    actual = browser_files(root, False)
    require(expected.keys() == actual.keys(), "Browser asset inventory differs from the managed outputs")
    for path, digest in expected.items():
        require(actual[path] == digest, f"{path}: browser asset differs from the managed output")


def verify_native_cores(transpiled, results):
    for variant, result in zip(("nest2d", "nest3d"), results):
        require(result["version"] == 1 and result["variant"] == variant
                and result["owner"] == f"os-dev:local-site-candidate:{variant}:react",
                f"{variant}: native release result belongs to another candidate")
        rows = [core for core in result["nativeCores"] if core["pluginId"] == "nest"]
        actual = {core["file"]: (core["bytes"], core["sha256"]) for core in rows}
        require(actual and len(actual) == len(rows) and actual == transpiled,
                f"{variant}: native core observations differ from the transpiled WebAssembly")


def verify(root, source_digest, component_digest, two, three, native_results=()):
    require((root / ".nojekyll").is_file(), "Missing Pages configuration")
    require((root / "CNAME").read_text().strip() == "nest.semio-tech.com", "Unexpected Pages domain")
    require(json.loads((root / "🧾️packed.json").read_text(encoding="utf-8"))
            == {"schema": "semio.web.packed-files/v1", "files": []},
            "Static Pages must declare direct core delivery")
    for mode in ("", "2d", "3d"):
        route = Route()
        route.feed((root / mode / "index.html").read_text(encoding="utf-8"))
        if mode:
            require(route.base == "/" and route.entries, f"{mode}: missing root base or module entry")
        else:
            require({"/2d/", "/3d/"}.issubset(route.links), "Landing page lacks both editor routes")
        for asset in route.assets:
            url = urlsplit(urljoin("https://nest.semio-tech.com/", asset))
            if url.netloc != "nest.semio-tech.com" and asset not in route.entries:
                continue
            path = (root / unquote(url.path).lstrip("/")).resolve()
            require(url.netloc == "nest.semio-tech.com" and path.is_relative_to(root) and path.is_file(),
                    f"{mode or 'landing'}: unresolved local resource")

    verify_browser_builds(root, (("2d", two), ("3d", three)))

    plugin = root / "🔌️plugin-modules" / "🪺️nest"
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

    transpiled = {row["path"]: row["sha256"] for row in browser["transpile"]["files"] if row["path"].endswith(".wasm")}
    if native_results:
        require(len(native_results) == 2, "Both native browser release results are required")
        records = [row for row in browser["transpile"]["files"] if row["path"].endswith(".wasm")]
        require(len(records) == len(transpiled), "Duplicate transpiled core observations")
        verify_native_cores({row["path"]: (row["bytes"], row["sha256"]) for row in records}, native_results)
    cores = {row["core"]: row["observation"] for row in browser["optimized"]}
    require(cores and len(cores) == len(browser["optimized"]) and cores.keys() == transpiled.keys(),
            "Optimized cores do not cover the transpiled WebAssembly")
    require({path.name for path in plugin.glob("*.wasm.gz.bin")} == {f"{core}.gz.bin" for core in cores},
            "Published WebAssembly does not match the optimized core inventory")
    for core, observation in cores.items():
        require(Path(core).name == core and observation["key"]["inputs"]["core"] == transpiled[core],
                "Optimizer input differs from transpiled core")
        record, = observation["files"]
        with gzip.open(plugin / f"{core}.gz.bin", "rb") as stream:
            header = stream.read(8)
            require(header == b"\x00asm\x01\x00\x00\x00", "Invalid optimized WebAssembly header")
            length = len(header)
            digest = hashlib.sha256(header)
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                length += len(block)
                require(length <= record["bytes"], "Optimized WebAssembly exceeds its declared size")
                digest.update(block)
        require(length == record["bytes"] and digest.hexdigest() == record["sha256"],
                "Published WebAssembly differs from its optimizer receipt")
    return len(cores)


if __name__ == "__main__":
    if len(sys.argv) not in (6, 8):
        sys.exit("Usage: verify.py SITE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D [NATIVE_RESULT_2D NATIVE_RESULT_3D]")
    try:
        native_results = tuple(json.loads(Path(path).read_text(encoding="utf-8")) for path in sys.argv[6:])
        count = verify(Path(sys.argv[1]).resolve(), sys.argv[2], sys.argv[3], Path(sys.argv[4]).resolve(), Path(sys.argv[5]).resolve(), native_results)
    except (OSError, EOFError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"Invalid Nest release: {error}")
    print(f"Verified both Nest routes and {count} optimized WebAssembly cores.")
