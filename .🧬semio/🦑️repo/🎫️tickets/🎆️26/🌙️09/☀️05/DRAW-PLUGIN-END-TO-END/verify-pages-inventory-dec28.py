from __future__ import annotations

import argparse
import gzip
import hashlib
from html.parser import HTMLParser
import json
import os
import re
import stat
from pathlib import Path, PurePosixPath
from urllib.parse import unquote, urlsplit


def selected_draw_cores(receipt: dict, base: str) -> dict:
    observation = receipt.get("transpile", {})
    if observation.get("key", {}).get("tools", {}).get("base") != base:
        raise ValueError("Issued Draw transpile base differs from the module")
    pattern = re.compile(re.escape(base) + r"[.]core[0-9]*[.]wasm")
    rows = [row for row in observation.get("files", []) if pattern.fullmatch(row["path"])]
    original = {row["path"]: {"bytes": row["bytes"], "sha256": row["sha256"]} for row in rows}
    if not original or len(original) != len(rows):
        raise ValueError("Invalid Draw transpile core coverage")

    optimized = receipt.get("optimized")
    if receipt.get("optimization") == "omitted" and optimized == []:
        return original
    if receipt.get("optimization") != "applied" or not isinstance(optimized, list):
        raise ValueError("Invalid Draw optimization mode")

    selected = {}
    for item in optimized:
        name, result = item["core"], item["observation"]
        key = result["key"]
        tools = key.get("tools")
        if (
            not isinstance(tools, dict) or tools.keys() != {"wasm-opt", "binary", "args"}
            or any(not isinstance(tools[field], str) or not tools[field] for field in ("wasm-opt", "args"))
            or not isinstance(tools["binary"], str) or not re.fullmatch(r"[a-f0-9]{64}", tools["binary"])
        ):
            raise ValueError(f"Invalid Draw optimization tool identity: {name}")
        inputs, files = key["inputs"], result["files"]
        if name in selected or name not in original or inputs.get("core") != original[name]["sha256"]:
            raise ValueError(f"Invalid Draw optimization input: {name}")
        if len(files) != 1 or files[0]["path"] != "core.wasm":
            raise ValueError(f"Invalid Draw optimization output: {name}")
        selected[name] = {field: files[0][field] for field in ("bytes", "sha256")}
    if selected.keys() != original.keys():
        raise ValueError("Invalid Draw optimized core coverage")
    return selected


def verify_draw_sources(sources: dict, workspace: Path | None, required: tuple[str, ...]) -> dict:
    rows = sources.get("rows")
    if not isinstance(rows, list) or not rows:
        raise ValueError("Missing issued Draw source roster")
    recorded = {}
    for row in rows:
        if not isinstance(row, list) or len(row) != 2 or not isinstance(row[0], str):
            raise ValueError("Invalid issued Draw source row")
        name, digest = row
        path = PurePosixPath(name)
        if (
            path.is_absolute() or not path.parts or ".." in path.parts or path.as_posix() != name
            or "\\" in name or name in recorded
            or (digest is not None and not (isinstance(digest, str) and re.fullmatch(r"[a-f0-9]{64}", digest)))
        ):
            raise ValueError(f"Invalid issued Draw source row: {name}")
        recorded[name] = digest
    ordered = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
    tree = hashlib.sha256(ordered).hexdigest()
    if tree != sources["sourceTreeDigest"]:
        raise ValueError("The issued Draw source roster digest differs from its rows")

    checked = 0
    if workspace is not None:
        workspace = workspace.resolve()
        for name in required:
            if recorded.get(name) is None:
                raise ValueError(f"Required source is absent from the issued Draw source roster: {name}")
        mismatched = []
        for name, digest in recorded.items():
            source = workspace / name
            try:
                if not source.resolve().is_relative_to(workspace):
                    raise ValueError(f"Issued Draw source resolves outside the workspace: {name}")
                mode = source.lstat().st_mode
            except FileNotFoundError:
                actual = None
            except (OSError, RuntimeError) as error:
                raise ValueError(f"Unprovable workspace input for the issued Draw source: {name}") from error
            else:
                if not stat.S_ISREG(mode):
                    raise ValueError(f"Unprovable workspace input for the issued Draw source: {name}")
                with source.open("rb") as stream:
                    actual = hashlib.file_digest(stream, "sha256").hexdigest()
            if actual != digest:
                mismatched.append(name)
        if mismatched:
            detail = "\n".join(mismatched[:12])
            raise ValueError(f"Issued Draw source does not match the current workspace ({len(mismatched)} paths):\n{detail}")
        checked = len(recorded)
    return {"sourceTreeDigest": tree, "recorded": len(recorded), "checked": checked}


def wasm_section_sizes(core: Path) -> dict:
    """📏 Measure the issued core's payload sections without loading its bodies."""
    fields = {0: "customBytes", 10: "codeBytes", 11: "dataBytes"}
    size = core.stat().st_size
    sizes = {field: 0 for field in fields.values()}
    with core.open("rb") as stream:
        if stream.read(8) != b"\x00asm\x01\x00\x00\x00":
            raise ValueError(f"Expected a WebAssembly core module: {core}")
        while section := stream.read(1):
            length = 0
            for shift in range(0, 35, 7):
                byte = stream.read(1)
                if not byte or shift == 28 and byte[0] > 15:
                    raise ValueError(f"Invalid WebAssembly section length: {core}")
                length |= (byte[0] & 127) << shift
                if not byte[0] & 128:
                    break
            if stream.tell() + length > size:
                raise ValueError(f"Truncated WebAssembly section: {core}")
            if field := fields.get(section[0]):
                sizes[field] += length
            stream.seek(length, os.SEEK_CUR)
    return {"uncompressedBytes": size, **sizes}


def verify_draw_runtime(
    root: Path, issued_core: Path, paths: dict, wasm: dict, *,
    vite_dist: Path | None, workspace: Path | None, required_sources: tuple[str, ...], require_start: bool,
) -> tuple[dict, dict, dict | None]:
    directory = "🔌️plugin-modules/🖍️draw/"
    suffix = ".core.wasm"
    if not issued_core.name.endswith(suffix) or not issued_core.is_file():
        raise ValueError(f"Expected the issued Draw core: {issued_core}")
    base = issued_core.name.removesuffix(suffix)
    issued = issued_core.parent
    receipt_name = "🧾️receipt.json"
    if directory + receipt_name not in paths:
        raise ValueError(f"Missing published Draw receipt: {receipt_name}")
    records = {}
    for name in (receipt_name, "🧾️sources.json", "🧾️transpile.json"):
        if not (issued / name).is_file():
            raise ValueError(f"Missing issued Draw receipt: {name}")
        content = (issued / name).read_bytes()
        path = directory + name
        if path in paths and (root / path).read_bytes() != content:
            raise ValueError(f"Published Draw receipt differs from the issued Draw receipt: {name}")
        records[name] = content

    receipt = records[receipt_name]
    component = json.loads(receipt)
    sources = json.loads(records["🧾️sources.json"])
    transpile = json.loads(records["🧾️transpile.json"])
    source_tree = component.get("sourceTreeDigest")
    raw_component = component.get("wasmSha256")
    component_identity = (component.get("schema"), component.get("pluginId"), component.get("profile"))
    if (
        component_identity != ("semio.plugin.component-receipt/v1", "draw", "release")
        or not all(isinstance(digest, str) and re.fullmatch(r"[a-f0-9]{64}", digest) for digest in (source_tree, raw_component))
        or sources.get("schema") != "semio.plugin.component-sources/v1"
        or sources.get("sourceTreeDigest") != source_tree
        or transpile.get("version") != 1
        or transpile.get("profile") != "release"
        or transpile.get("rawComponentSha256") != raw_component
        or transpile.get("componentReceiptSha256") != hashlib.sha256(receipt).hexdigest()
    ):
        raise ValueError("The issued Draw receipts do not identify the same release component")

    native_sources = verify_draw_sources(sources, workspace, required_sources)
    expected_cores = selected_draw_cores(transpile, base)
    replacements = {}
    primary = None
    pattern = re.compile(re.escape(base) + r"[.]core[0-9]*[.]wasm")
    for source in sorted(issued.glob(f"{base}.core*.wasm")):
        if not pattern.fullmatch(source.name):
            continue
        with source.open("rb") as stream:
            facts = {"bytes": source.stat().st_size, "sha256": hashlib.file_digest(stream, "sha256").hexdigest()}
        if expected_cores.get(source.name) != facts:
            raise ValueError(f"Issued file for selected Draw core differs from its transpile receipt: {source.name}")
        names = [source.name + ".gz.bin", f"{source.stem}-{facts['sha256'][:16]}.wasm.gz.bin"]
        matches = [name for name in names if directory + name in wasm]
        if len(matches) != 1 or wasm[directory + matches[0]] != facts:
            raise ValueError(f"Missing or different issued Draw core: {source.name}")
        replacements[source.name] = matches[0]
        if source.name == issued_core.name:
            primary = facts
    if primary is None or replacements.keys() != expected_cores.keys() or {directory + name for name in replacements.values()} != {path for path in wasm if path.startswith(directory)}:
        raise ValueError("Packaged Draw cores differ from the issued Draw core set")

    binding = base + ".js"
    if directory + binding not in paths or not (issued / binding).is_file():
        raise ValueError("Missing issued Draw binding")
    requests = re.compile(r"""getCoreModule\((['"])([^'"]+)\1\)""")
    raw = (issued / binding).read_bytes().decode("utf-8")
    if set(name for _, name in requests.findall(raw)) != set(replacements):
        raise ValueError("Issued Draw binding requests different core files")
    expected = requests.sub(lambda match: f"getCoreModule({match[1]}{replacements[match[2]]}{match[1]})", raw)
    if (root / (directory + binding)).read_bytes() != expected.encode("utf-8"):
        raise ValueError("Packaged Draw binding differs from the issued binding after the core URL rewrite")
    if vite_dist is not None:
        for name, content in records.items():
            copy = vite_dist / (directory + name)
            if not copy.is_file() or copy.is_symlink() or copy.read_bytes() != content:
                raise ValueError(f"Issued Vite Draw receipt differs from the native module: {name}")
    startup = None
    if require_start:
        startup_paths = sorted(directory + name for name in (binding, *replacements.values()))
        for name in startup_paths:
            if paths[name].get("start") is not True:
                raise ValueError(f"Draw runtime file is missing from verified startup: {name}")
        startup = {"files": startup_paths, "bytes": sum(paths[name]["bytes"] for name in startup_paths)}
    return {**primary, "sections": wasm_section_sizes(issued_core)}, native_sources, startup


class LaunchPage(HTMLParser):
    def __init__(self):
        super().__init__()
        self.entries = []
        self.previews = {}
        self.manifests = []
        self.styles = []
        self.startup_styles = []
        self.bases = []
        self.robots = []
        self.template_depth = 0

    def handle_starttag(self, tag, attrs):
        if tag == "template":
            self.template_depth += 1
            return
        if self.template_depth:
            return
        attributes = dict(attrs)
        if tag == "base":
            self.bases.append(attributes.get("href"))
        if tag == "meta" and attributes.get("name", "").lower() == "robots":
            self.robots.append(attributes.get("content", ""))
        if tag == "script" and attributes.get("type") == "module":
            self.entries.append(attributes.get("src"))
        if tag == "link" and attributes.get("rel") == "manifest":
            self.manifests.append(attributes.get("href"))
        if tag == "link" and attributes.get("rel") == "stylesheet":
            if href := attributes.get("href"):
                self.styles.append(href)
            if href := attributes.get("data-semio-startup-style"):
                self.startup_styles.append(href)
        if tag == "meta" and (property_name := attributes.get("property")):
            self.previews.setdefault(property_name, []).append(attributes.get("content"))

    def handle_endtag(self, tag):
        if tag == "template" and self.template_depth:
            self.template_depth -= 1


def read_launch_page(path: Path) -> LaunchPage:
    html = LaunchPage()
    html.feed(path.read_text(encoding="utf-8"))
    html.close()
    return html


def module_entries(path: Path) -> list[str | None]:
    return read_launch_page(path).entries


def verify_draw_install(root: Path, paths: dict) -> dict:
    manifest_name = "manifest.webmanifest"
    icons = {"icon-192.png": 192, "icon-512.png": 512}
    social = "https://draw.semio-tech.com/social.png"
    for name in (manifest_name, *icons):
        if paths.get(name, {}).get("start") is not True:
            raise ValueError(f"Draw installation asset is missing from offline startup: {name}")
    manifest = json.loads((root / manifest_name).read_bytes())
    for name, value in {"start_url": "./", "scope": "./", "display": "standalone"}.items():
        if manifest.get(name) != value:
            raise ValueError(f"Draw installation manifest has invalid {name}")
    expected_icons = [{"src": name, "sizes": f"{size}x{size}", "type": "image/png"} for name, size in icons.items()]
    if manifest.get("icons") != expected_icons:
        raise ValueError("Draw installation manifest does not declare its exact icons")
    for name, size in {**{name: (size, size) for name, size in icons.items()}, "social.png": (1200, 630)}.items():
        if name not in paths:
            raise ValueError(f"Draw preview image is missing from the release inventory: {name}")
        with (root / name).open("rb") as stream:
            header = stream.read(24)
        if header[:16] != bytes.fromhex("89504e470d0a1a0a0000000d49484452") or len(header) != 24:
            raise ValueError(f"Draw preview image is not PNG: {name}")
        if (int.from_bytes(header[16:20], "big"), int.from_bytes(header[20:24], "big")) != size:
            raise ValueError(f"Draw preview image has incorrect dimensions: {name}")
    preview = {"og:image": [social], "og:image:width": ["1200"], "og:image:height": ["630"]}
    for name in ("index.html", "404.html"):
        page = read_launch_page(root / name)
        if page.manifests != ["/" + manifest_name] or any(page.previews.get(key) != value for key, value in preview.items()):
            raise ValueError(f"Draw launch page does not declare the install manifest and preview: {name}")
    return {"manifest": manifest_name, "icons": list(icons), "social": social}


def verify_launch_pages(root: Path, paths: dict) -> str:
    boot = [path for path, row in paths.items() if path.startswith("semio-boot-") and row.get("start")]
    if len(boot) != 1:
        raise ValueError("Expected one listed startup bootstrap")
    name = boot[0]
    if name != f"semio-boot-{paths[name]['sha256'][:16]}.js":
        raise ValueError("Packaged bootstrap filename differs from the verified bytes")
    for page in ("index.html", "404.html"):
        if module_entries(root / page) != ["/" + name]:
            raise ValueError(f"{page} bootstrap must be the single published startup module")
    recovery = read_launch_page(root / "404.html")
    if recovery.bases != ["/"] or not any("noindex" in (content or "").lower().replace(",", " ").split() for content in recovery.robots):
        raise ValueError("404 recovery page needs the root base and noindex")
    return name


def development_file(path: str) -> bool:
    return path.endswith((".map", ".d.ts")) or PurePosixPath(path).name in {
        ".semio-artifact.json", ".semio-vite-sources.json", "🧾️sources.json", "🧾️transpile.json", ".DS_Store",
    }


def verify_vite_runtime(root: Path, vite_dist: Path, paths: dict, entry: str) -> dict:
    receipt = ".semio-artifact.json"
    if not (vite_dist / receipt).is_file():
        raise ValueError("Missing issued Vite custody receipt")
    raw = (vite_dist / receipt).read_bytes()
    if receipt in paths and (root / receipt).read_bytes() != raw:
        raise ValueError("Packaged Vite custody receipt differs from the issued distribution")
    facts = json.loads(raw)
    if (facts.get("version"), facts.get("owner")) != (1, "os-dev:draw:react"):
        raise ValueError("Invalid Draw Vite custody receipt")

    issued_assets = [path for path in facts["files"] if path.startswith("assets/") and not development_file(path)]
    packaged_assets = {path for path in paths if path.startswith("assets/")}
    if not issued_assets or set(issued_assets) != packaged_assets or len(issued_assets) != len(packaged_assets):
        raise ValueError("Packaged Vite asset set differs from the issued distribution")
    modules = module_entries(vite_dist / "index.html")
    if len(modules) != 1 or entry not in packaged_assets or modules[0] not in (entry, "/" + entry, "./" + entry):
        raise ValueError("Packaged entry differs from the issued Vite entry")

    for path in issued_assets:
        source = vite_dist / path
        if not source.is_file() or source.is_symlink() or source.stat().st_size != paths[path]["bytes"]:
            raise ValueError(f"Missing or different issued Vite asset: {path}")
        with source.open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != paths[path]["sha256"]:
                raise ValueError(f"Packaged asset differs from the issued Vite asset: {path}")
    return {"entry": entry, "assets": len(issued_assets), "receiptSha256": hashlib.sha256(raw).hexdigest()}


def witness_rows(rows: object, description: str, *, maximum: int | None = None, ordered: bool = True) -> dict:
    if maximum is None:
        maximum = 4096 if description == "inputs" else 2048
    if not isinstance(rows, list) or not 1 <= len(rows) <= maximum:
        raise ValueError(f"Missing Vite source witness {description}")
    admitted = {}
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"path", "bytes", "sha256"} or not isinstance(row["path"], str):
            raise ValueError(f"Invalid Vite source witness {description} row")
        name, size, digest = row["path"], row["bytes"], row["sha256"]
        path = PurePosixPath(name)
        if (
            path.is_absolute() or not path.parts or ".." in path.parts or path.as_posix() != name
            or "\\" in name or "\x00" in name or name in admitted or type(size) is not int or size < 0
            or not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest)
        ):
            raise ValueError(f"Invalid Vite source witness {description}: {name}")
        admitted[name] = row
    if ordered and list(admitted) != sorted(admitted, key=str.encode):
        raise ValueError(f"Unordered Vite source witness {description}")
    return admitted


def matches_witness(root: Path, name: str, row: dict) -> bool:
    file = root / name
    if not file.resolve().is_relative_to(root) or file.is_symlink() or not file.is_file():
        return False
    if file.stat().st_size != row["bytes"]:
        return False
    with file.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest() == row["sha256"]


def verify_producer(workspace: Path, vite_dist: Path, producer: dict, owner: str, required: set[str]) -> dict:
    run_id = producer.get("id")
    if not isinstance(run_id, str) or not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", run_id):
        raise ValueError("Invalid pinned Vite producer run ID")
    workspace = workspace.resolve()
    run = workspace / ".cache" / "f" / "runs" / run_id
    receipt, log = run / "run.json", run / "output.log"
    if not run.resolve().is_relative_to(workspace) or any(file.is_symlink() or not file.is_file() for file in (receipt, log)):
        raise ValueError("The pinned Vite producer run receipt is unavailable")
    outcome = json.loads(receipt.read_bytes())
    if not isinstance(outcome, dict) or type(outcome.get("version")) is not int or type(outcome.get("exitCode")) is not int or (
        outcome.get("version"), outcome.get("id"), outcome.get("command"), outcome.get("state"), outcome.get("exitCode"),
    ) != (1, run_id, producer.get("command"), "finished", 0):
        raise ValueError("The pinned Vite producer did not finish its expected command successfully")

    record = None
    with log.open("rb") as stream:
        limit = 8_388_608
        while raw := stream.readline(limit + 1):
            if len(raw) > limit:
                raise ValueError("The pinned Vite producer output contains an oversized record")
            if not raw.lstrip().startswith(b'{"browserArtifact":'):
                continue
            if record is not None:
                raise ValueError("The pinned Vite producer published more than one artifact record")
            record = json.loads(raw)
    artifact = record.get("browserArtifact") if isinstance(record, dict) and set(record) == {"browserArtifact"} else None
    if not isinstance(artifact, dict) or set(artifact) != {"version", "path", "owner", "files"} or type(artifact["version"]) is not int or (
        artifact["version"], artifact["owner"],
    ) != (1, owner):
        raise ValueError("The pinned producer did not publish its Draw artifact record")
    path = artifact["path"]
    if not isinstance(path, str) or not Path(path).is_absolute() or Path(path).resolve() != vite_dist.resolve():
        raise ValueError("The pinned Vite producer published a different output directory")
    if vite_dist.is_symlink() or not vite_dist.is_dir():
        raise ValueError("The pinned Vite output is not a regular directory")
    directory = vite_dist.resolve()
    rows = witness_rows(artifact["files"], "producer files", maximum=8192, ordered=False)
    if not required.issubset(rows):
        raise ValueError("The pinned Vite artifact record omits required distribution files")
    remaining = set(rows)
    for base, directories, files in os.walk(directory, followlinks=False):
        root = Path(base)
        if any((root / name).is_symlink() for name in directories):
            raise ValueError("The pinned Vite distribution contains a symlink directory")
        for file in files:
            name = (root / file).relative_to(directory).as_posix()
            if name not in remaining or not matches_witness(directory, name, rows[name]):
                raise ValueError(f"Vite file differs from the pinned producer generation: {name}")
            remaining.remove(name)
    if remaining:
        raise ValueError(f"The pinned Vite producer generation is missing a file: {min(remaining)}")
    return rows


NATIVE_OWNER = "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser"
NATIVE_COMMAND = "repo capacity run --memory=1280 -- repo ./📜️script.ts dev browser-describe draw"


def verify_vite_producer(workspace: Path, vite_dist: Path, producer: dict) -> dict:
    return verify_producer(workspace, vite_dist, producer, "os-dev:draw:react", {".semio-artifact.json", ".semio-vite-sources.json", "index.html"})


def verify_native_producer(workspace: Path, module: Path, producer: dict) -> dict:
    if producer.get("command") != NATIVE_COMMAND:
        raise ValueError("The pinned native producer command is not the official Draw producer")
    return verify_producer(workspace, module, producer, NATIVE_OWNER, {".semio-artifact.json", "🔣️.json", "🛂️.descriptor.semio", "🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json"})


def verify_native_packaged_files(paths: dict, producer: dict, base: str) -> None:
    prefix = "🔌️plugin-modules/🖍️draw/"
    binding = base + ".js"
    for path, row in paths.items():
        if not path.startswith(prefix):
            continue
        name = path.removeprefix(prefix)
        if name == binding or re.fullmatch(re.escape(base) + r"[.]core[0-9]*(?:-[0-9a-f]{16})?[.]wasm[.]gz[.]bin", name):
            continue
        if name not in producer or any(row[key] != producer[name][key] for key in ("bytes", "sha256")):
            raise ValueError(f"Packaged Draw module differs from the pinned native generation: {name}")


def verify_public_assets(workspace: Path, producer: dict, published: dict) -> int:
    prefix = "🖼️assets/"
    issued = {name for name in producer if name.startswith(prefix) and not development_file(name)}
    delivered = {name for name in published if name.startswith(prefix)}
    if issued != delivered:
        raise ValueError(f"Packaged public asset inventory differs from the Vite generation: {min(issued ^ delivered)}")
    modules = workspace.resolve() / "🧰️framework/🔨️modules"
    for name in sorted(issued):
        row = producer[name]
        if any(published[name][key] != row[key] for key in ("bytes", "sha256")):
            raise ValueError(f"Packaged public asset differs from the Vite generation: {name}")
        if not matches_witness(modules, name, row):
            raise ValueError(f"Issued public asset differs from the workspace source: {name}")
    return len(issued)


def verify_startup_styles(root: Path, vite_root: Path, startup: list[str]) -> list[str]:
    def coordinate(href: str) -> str:
        value = urlsplit(href)
        return "" if value.scheme or value.netloc else unquote(value.path).removeprefix("./").lstrip("/")

    covered = set(startup)
    expected = [coordinate(href) for href in read_launch_page(vite_root / "index.html").styles if coordinate(href) in covered]
    expected_paths = set(expected)
    for name in ("index.html", "404.html"):
        page = read_launch_page(root / name)
        parked = [coordinate(href) for href in page.startup_styles]
        if parked != expected or any(coordinate(href) in expected_paths for href in page.styles):
            raise ValueError(f"{name} did not defer the exact verified startup styles")
    return expected


def verify_vite_sources(vite_dist: Path, paths: dict, workspace: Path | None, required: tuple[str, ...], entry: str) -> dict | None:
    name = ".semio-vite-sources.json"
    witness = vite_dist / name
    if not witness.exists() and not required:
        return None
    if not witness.is_file() or witness.is_symlink():
        raise ValueError("The frontend source witness was not issued with the Vite artifact")
    custody = json.loads((vite_dist / ".semio-artifact.json").read_bytes())
    owned = set(custody["files"])
    if name not in owned:
        raise ValueError("The frontend source witness was not issued with the Vite custody receipt")
    if witness.stat().st_size > 4_194_304:
        raise ValueError("The Vite source witness exceeds its size limit")
    raw = witness.read_bytes()
    record = json.loads(raw)
    if (record.get("version"), record.get("owner")) != (2, "os-dev:draw:react"):
        raise ValueError("Invalid Draw Vite source witness")
    inputs = witness_rows(record.get("inputs"), "inputs")
    for name in inputs:
        if re.search(r"[:?#]", name) or any(
            part.startswith(".") or part == "node_modules" for part in name.split("/")
        ):
            raise ValueError(f"Invalid authored Vite module: {name}")
    outputs = witness_rows(record.get("outputs"), "outputs")
    assets = {path for path in paths if path.startswith("assets/")}
    if set(outputs) != assets:
        raise ValueError("The Vite source witness does not cover the exact published asset set")
    startup = record.get("startup")
    if (
        not isinstance(startup, list) or not startup or any(not isinstance(path, str) or path not in outputs for path in startup)
        or startup != sorted(set(startup), key=str.encode) or entry not in startup
    ):
        raise ValueError("Invalid Draw Vite startup asset set")
    for path in startup:
        published = paths[path]
        if published.get("start") is not True or any(published[key] != outputs[path][key] for key in ("bytes", "sha256")):
            raise ValueError(f"Vite startup file differs from its witness: {path}")
    for path, row in outputs.items():
        if path not in owned or not matches_witness(vite_dist, path, row):
            raise ValueError(f"Vite witness output differs from the issued distribution: {path}")

    checked = 0
    if workspace is not None:
        workspace = workspace.resolve()
        for path in required:
            if path not in inputs:
                raise ValueError(f"Required source is absent from the Vite source witness: {path}")
        mismatched = [path for path, row in inputs.items() if not matches_witness(workspace, path, row)]
        if mismatched:
            detail = "\n".join(sorted(mismatched)[:12])
            raise ValueError(f"Vite input differs from the current workspace ({len(mismatched)} paths):\n{detail}")
        checked = len(inputs)
    return {"recorded": len(inputs), "checked": checked, "assets": len(assets), "startup": startup, "sha256": hashlib.sha256(raw).hexdigest()}


def inspect(
    root: Path,
    draw_core: Path | None = None,
    *,
    require_release: bool = False,
    installed: bool = False,
    vite_dist: Path | None = None,
    workspace: Path | None = None,
    required_sources: tuple[str, ...] = (),
    required_vite_sources: tuple[str, ...] = (),
    vite_producer: dict | None = None,
    native_producer: dict | None = None,
    require_producers: bool = False,
) -> dict:
    """🔎 Check release structure; official release entry points require both producer runs."""
    if required_sources and (workspace is None or draw_core is None):
        raise ValueError("Native source verification requires the issued core and a workspace")
    if workspace is not None and draw_core is None and vite_dist is None:
        raise ValueError("Workspace verification requires the issued Draw core or Vite distribution")
    if required_vite_sources and (workspace is None or vite_dist is None):
        raise ValueError("Vite source verification requires the issued frontend and a workspace")
    if vite_producer is not None and (workspace is None or vite_dist is None):
        raise ValueError("Vite producer verification requires the issued frontend and a workspace")
    if native_producer is not None and (workspace is None or draw_core is None):
        raise ValueError("Native producer verification requires the issued core and a workspace")
    if require_producers and (not require_release or vite_producer is None or native_producer is None):
        raise ValueError("A production release requires both pinned producer runs")
    producer_files = verify_vite_producer(workspace, vite_dist, vite_producer) if vite_producer is not None else None
    native_files = verify_native_producer(workspace, draw_core.parent, native_producer) if native_producer is not None else None
    manifest_text = (root / "semio-release.json").read_bytes()
    manifest = json.loads(manifest_text)
    assert manifest["schema"] == "semio.release/v1"
    assert manifest["kind"] in {"preview", "release"}
    if require_release:
        if manifest["kind"] != "release":
            raise ValueError(f"Expected a production release, found {manifest['kind']}")
        if draw_core is None:
            raise ValueError("A production release requires the issued Draw core")
        if vite_dist is None:
            raise ValueError("A production release requires the issued Draw Vite distribution")
        receipt = root / ".semio-site.json"
        if not receipt.is_file() or receipt.is_symlink():
            raise ValueError("A production release requires its managed site receipt")
    worker = (root / "semio-offline.js").read_bytes()
    prefix = b"const RELEASE = " + manifest_text + b";\n"
    if not worker.startswith(prefix):
        raise ValueError("The worker manifest differs from the published manifest")
    body_digest = hashlib.sha256(worker[len(prefix):]).hexdigest()
    version_payload = json.dumps(
        [manifest["kind"], manifest["files"], body_digest], ensure_ascii=False, separators=(",", ":")
    ).encode()
    if hashlib.sha256(version_payload).hexdigest() != manifest["version"]:
        raise ValueError("The worker identity differs from the release version")
    assert (root / ".nojekyll").is_file()
    paths = {}
    wasm = {}
    for row in manifest["files"]:
        path = row["path"]
        relative = PurePosixPath(path)
        assert not relative.is_absolute() and ".." not in relative.parts
        assert path == relative.as_posix() and path not in paths
        file = root / path
        assert len(str(file).encode("utf-16-le")) // 2 <= 256, path
        assert file.is_file() and not file.is_symlink() and file.resolve().is_relative_to(root)
        assert file.stat().st_size == row["bytes"] and row["bytes"] <= 100 * 1024**2, path
        with file.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == row["sha256"], path
        if require_release and re.search(r"\.core\d*(?:-[0-9a-f]{16})?\.wasm\.gz\.bin$", path) and row.get("content") is None:
            raise ValueError(f"Missing decoded core identity: {path}")
        if row.get("content") is not None or path.endswith(".wasm.gz.bin"):
            digest = hashlib.sha256()
            length = 0
            with gzip.open(file, "rb") as stream:
                assert stream.peek(4)[:4] == b"\x00asm", path
                while chunk := stream.read(1024**2):
                    length += len(chunk)
                    digest.update(chunk)
            decoded = {"bytes": length, "sha256": digest.hexdigest()}
            if content := row.get("content"):
                assert decoded == content, path
            wasm[path] = decoded
        paths[path] = row
    assert paths[manifest["entry"]]["start"]
    assert paths["index.html"]["start"] and paths["404.html"]["start"]
    if require_release and any(development_file(path) for path in paths):
        raise ValueError("The published inventory includes development custody files")
    launch = verify_launch_pages(root, paths) if require_release or vite_dist is not None else None
    installation = verify_draw_install(root, paths) if require_release else None
    if launch is None:
        assert any(path.startswith("semio-boot-") and paths[path]["start"] for path in paths)
    if require_release and "🧾️packed.json" not in paths:
        raise ValueError("A production release requires its packed files manifest")
    if "🧾️packed.json" in paths:
        assert paths["🧾️packed.json"]["start"]
        packed = json.loads((root / "🧾️packed.json").read_bytes())
        assert packed["schema"] == "semio.web.packed-files/v1" and isinstance(packed["files"], list)
    draw, native_sources, runtime_startup = verify_draw_runtime(
        root, draw_core, paths, wasm, vite_dist=vite_dist, workspace=workspace, required_sources=required_sources, require_start=require_release,
    ) if draw_core is not None else (None, None, None)
    if native_files is not None:
        verify_native_packaged_files(paths, native_files, draw_core.name.removesuffix(".core.wasm"))
        if verify_native_producer(workspace, draw_core.parent, native_producer) != native_files:
            raise ValueError("The pinned native generation changed during verification")
        native_sources["producerRun"] = native_producer["id"]
    vite = verify_vite_runtime(root, vite_dist, paths, manifest["entry"]) if vite_dist is not None else None
    vite_sources = verify_vite_sources(vite_dist.resolve(), paths, workspace, required_vite_sources, manifest["entry"]) if vite_dist is not None else None
    if producer_files is not None:
        if vite["receiptSha256"] != producer_files[".semio-artifact.json"]["sha256"] or (
            vite_sources is None or vite_sources["sha256"] != producer_files[".semio-vite-sources.json"]["sha256"]
        ):
            raise ValueError("The Vite custody or source witness differs from the pinned producer generation")
        for name, row in paths.items():
            if name.startswith("assets/") and (
                name not in producer_files or any(row[key] != producer_files[name][key] for key in ("bytes", "sha256"))
            ):
                raise ValueError(f"Packaged asset differs from the pinned Vite producer generation: {name}")
        vite["producerRun"] = vite_producer["id"]
        vite["publicAssetsChecked"] = verify_public_assets(workspace, producer_files, paths)
    if require_release and vite_sources is not None:
        vite_sources["deferredStyles"] = verify_startup_styles(root, vite_dist.resolve(), vite_sources["startup"])
    promotion = root / ".semio-site.json"
    if promotion.is_file():
        receipt = json.loads(promotion.read_bytes())
        assert receipt["version"] == 1
        pinned = {row["path"]: row for row in receipt["files"]}
        assert len(pinned) == len(receipt["files"])
        if not installed:
            assert set(pinned) == set(paths) | {".nojekyll", "semio-release.json", "semio-offline.js"}
        for path, row in paths.items():
            if path in pinned:
                assert pinned[path] == {field: row[field] for field in ("path", "bytes", "sha256")}, path
        for path in set(pinned) - set(paths):
            relative = PurePosixPath(path)
            assert not relative.is_absolute() and ".." not in relative.parts and relative.as_posix() == path
            file = root / path
            assert file.is_file() and not file.is_symlink() and file.resolve().is_relative_to(root)
            content = file.read_bytes()
            assert pinned[path]["bytes"] == len(content)
            assert pinned[path]["sha256"] == hashlib.sha256(content).hexdigest()
    return {
        "kind": manifest["kind"],
        "version": manifest["version"],
        "files": len(paths),
        "bytes": sum(row["bytes"] for row in paths.values()),
        "prefetchedFiles": sum(bool(row.get("start")) for row in paths.values()),
        "prefetchedBytes": sum(row["bytes"] for row in paths.values() if row.get("start")),
        "largest": sorted(paths.values(), key=lambda row: row["bytes"], reverse=True)[:3],
        "gzipWasmFiles": len(wasm),
        "drawCore": draw,
        "nativeSources": native_sources,
        "drawRuntimeStartup": runtime_startup,
        "bootstrap": launch,
        "install": installation,
        "vite": vite,
        "viteSources": vite_sources,
        "promotionReceiptSha256": hashlib.sha256(promotion.read_bytes()).hexdigest()
        if promotion.is_file() else None,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("site", type=Path)
    parser.add_argument("--draw-core", type=Path)
    parser.add_argument("--vite-dist", type=Path)
    parser.add_argument("--workspace", type=Path, help="check the issued Draw source roster against a workspace")
    parser.add_argument("--source-input", action="append", default=[], help="require and check this recorded repository-relative native input")
    parser.add_argument("--vite-source-input", action="append", default=[], help="require and check this repository-relative frontend input")
    parser.add_argument("--release", action="store_true", help="require production release evidence")
    parser.add_argument("--installed", action="store_true", help="allow native receipt to omit unchanged unowned files")
    args = parser.parse_args()
    native_inputs = tuple(args.source_input)
    vite_inputs = tuple(args.vite_source_input)
    producer = None
    native_producer = None
    if args.release:
        if args.workspace is None:
            parser.error("A production release preflight requires its workspace")
        policy = json.loads(Path(__file__).with_name("draw-release-required-sources.json").read_bytes())
        producer = policy["viteProducer"]
        native_producer = policy["nativeProducer"]
        native_inputs = tuple(dict.fromkeys([*policy["native"], *native_inputs]))
        vite_inputs = tuple(dict.fromkeys([*policy["vite"], *vite_inputs]))
    try:
        report = inspect(
            args.site.resolve(), args.draw_core, require_release=args.release, installed=args.installed,
            vite_dist=args.vite_dist, workspace=args.workspace, required_sources=native_inputs,
            required_vite_sources=vite_inputs, vite_producer=producer, native_producer=native_producer, require_producers=args.release,
        )
    except ValueError as error:
        parser.error(str(error))
    print(json.dumps(report, indent=2, ensure_ascii=False))
