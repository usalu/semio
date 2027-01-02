"""🧪️ Assemble and test the next Block Pages candidate after the managed guest build."""

import argparse
import gzip
from hashlib import file_digest, sha256
import json
import os
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
from shutil import copyfile
from tempfile import TemporaryDirectory
import subprocess
from time import monotonic, sleep
from urllib.parse import unquote
import zlib


BLOCK_MODULE = Path("🔌️plugin-modules/🧱️block")
PUZZLE_MODULE = Path("🔌️plugin-modules/🧩️puzzle")
PUZZLE_RELEASE_RECEIPT = Path(".cache/b/p/m/browser/release/modules/🧩️puzzle/🧾️receipt.json")
BROWSER_PRODUCTS = Path(".cache/b/p/m/vite/release")
BLOCK_BROWSER_WITNESS = ".semio-vite-sources.json"
BLOCK_BROWSER_CONTRACT = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🧱️block.json")
SITE_SCRIPT = "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"


BLOCK_ARTIFACTS = Path("✏️s/🔌️plugins/🧱️block/🗿️artifacts")
ARTIFACT_EDITOR = Path("🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
PLUGIN_SOURCE = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
RAW_MEDIA_SOURCE = PLUGIN_SOURCE / "📜️declaration/🎞️media/📥️original-media"
CATALOG_BUNDLE_CODEC = BLOCK_ARTIFACTS.parent / "🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"
BLOCK_RELEASE_INPUTS = (
    Path("🌎️hub/🧩️compositions/🧱️block/🦀️.rs"),
    CATALOG_BUNDLE_CODEC,
    BLOCK_ARTIFACTS / "🧊️3d" / ARTIFACT_EDITOR / "📋️manifest/🦀️.rs",
    BLOCK_ARTIFACTS / "🧊️3d" / ARTIFACT_EDITOR / "📂️brep-import/🦀️.rs",
    BLOCK_ARTIFACTS / "🖐️5d" / ARTIFACT_EDITOR / "🦀️.rs",
    BLOCK_ARTIFACTS / "🖐️5d" / ARTIFACT_EDITOR / "📂️brep-import/🦀️.rs",
    BLOCK_ARTIFACTS.parent / "🌉️hubs/🧊️brep/🖼️picker-preview/🦀️.rs",
    RAW_MEDIA_SOURCE / "🧾️picker.rs",
    RAW_MEDIA_SOURCE / "🛂️guest.rs",
    RAW_MEDIA_SOURCE / "🧭️runtime.rs",
    PLUGIN_SOURCE / "⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs",
    PLUGIN_SOURCE / "⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/🦀️.rs",
    Path("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🎞️original-media.rs"),
    PLUGIN_SOURCE / "🧬️schema/📜️events.wit",
    PLUGIN_SOURCE / "🧬️schema/📜️reactor.wit",
)

PUZZLE_ARTIFACTS = Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts")
PUZZLE_ASSEMBLY = PUZZLE_ARTIFACTS.parent / "🔨️modules/🧩️assembly"
PUZZLE_HANDOFF_INPUTS = {
    "puzzle2d": tuple(PUZZLE_ARTIFACTS / "◻️2d" / ARTIFACT_EDITOR / path for path in (
        "🚀️app-assembly/🦀️.rs", "🖌️session/🦀️.rs", "📌️panels/🛍️catalogue/🦀️.rs", "🕹️interaction/🦀️.rs",
        "🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs",
    )),
    "puzzle3d": (CATALOG_BUNDLE_CODEC,) + tuple(PUZZLE_ARTIFACTS / "🧊️3d" / ARTIFACT_EDITOR.parent / path for path in (
        "🚪️io/🧩️catalog-bundles/🦀️.rs", "🚪️io/🧩️catalog-bundles/🧳️staged/🦀️.rs",
        "✏️editor/📌️panels/🔍️inspection/🦀️.rs",
        "✏️editor/📬️store-preparation/🦀️.rs",
        "✏️editor/🧵️retained/🗂️document/🔍️patch-inspector-work/🦀️.rs",
        "✏️editor/🧵️retained/🗂️document/➕️add-object-kind-work/🦀️.rs",
        "🧬️schema/📚️document-model/🦀️.rs",
        "🧬️schema/🧬️mutations/🧊️object/🧱change-object-mesh/🦀️.rs",
        "🧬️schema/🧬️mutations/🧊️object/🧱change-object-mesh/🎟️validation/🦀️.rs",
        "🧬️schema/🧬️mutations/🧊️object/🏗️change-object-kind/↩️inverse/🦀️.rs",
    )),
    "puzzle5d": (CATALOG_BUNDLE_CODEC,) + tuple(PUZZLE_ASSEMBLY / path for path in (
        "🦀️.rs", "🗂️delivery/🦀️.rs", "🧊️stream-stl.rs", "🧰️glb-scene-prepare.rs",
        "🪟️glb-scene.rs", "🧵️glb-stl-pump.rs", "📖️glb-ranges.rs", "🔺️glb-triangles.rs",
    )) + tuple(PUZZLE_ARTIFACTS / "🖐️5d" / ARTIFACT_EDITOR.parent / path for path in (
        "✏️editor/✍️artifact-editor/📥️catalog-file/🦀️.rs",
        "✏️editor/✍️artifact-editor/🦀️.rs",
        "✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🦀️.rs",
        "✏️editor/🧩️entities/🦀️.rs",
        "✏️editor/📌️panels/🔍️inspection/🦀️.rs",
        "✏️editor/👆️gestures/🩹️patches/🦀️.rs",
        "🧬️schema/🧬️mutations/🎯select-part3d-representation/🦀️.rs",
        "🧬️schema/📸️snapshot/🦀️.rs",
        "👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🦀️.rs",
        "🚪️io/🧊️assembly/🦀️.rs",
        "✏️editor/🎮️commands/📤️export-snapshot/🦀️.rs",
        "✏️editor/🧵️retained/🦀️.rs",
        "✏️editor/🧵️retained/📤️export.rs",
        "✏️editor/🧵️retained/📤️stl-command.rs",
        "✏️editor/🧵️retained/📤️stl-assembly/🦀️.rs",
        "✏️editor/🧵️retained/📤️stl-assembly/🧩️piece.rs",
        "✏️editor/🧵️retained/📤️stl-output-sink/🦀️.rs",
        "✏️editor/🧵️retained/📥️stl-source.rs",
        "✏️editor/🧵️retained/📥️stl-metadata/🦀️.rs",
        "✏️editor/🧵️retained/📥️stl-geometry/🦀️.rs",
        "✏️editor/🗣️terminology/🦀️.rs",
        "✏️editor/🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs",
    )),
}


def verify_guest_source_cut(provenance: Path, expected_digest: str, workspace: Path, required: tuple[Path, ...]) -> None:
    """🧾️ Bind the verified guest to the current authored sources exercised by its release gate."""
    manifest = json.loads(provenance.read_bytes())
    if not isinstance(manifest, dict) or manifest.get("schema") != "semio.plugin.component-sources/v1":
        raise ValueError("Invalid guest source provenance schema")
    rows = manifest.get("rows")
    if not isinstance(rows, list) or not rows:
        raise ValueError("Invalid guest source list")
    recorded = {}
    for row in rows:
        if (not isinstance(row, list) or len(row) != 2 or not isinstance(row[0], str) or not row[0]
                or (row[1] is not None and (not isinstance(row[1], str) or not re.fullmatch(r"[a-f0-9]{64}", row[1])))):
            raise ValueError("Invalid guest source row")
        name, digest = row
        if name in recorded:
            raise ValueError(f"Guest source list has a duplicate path {name}")
        recorded[name] = digest
    encoded = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    if manifest.get("sourceTreeDigest") != expected_digest or sha256(encoded).hexdigest() != expected_digest:
        raise ValueError("The guest source list digest differs from its component receipt")
    for relative in required:
        name = relative.as_posix()
        source = workspace / relative
        if recorded.get(name) is None or not source.is_file():
            raise ValueError(f"Required component source is absent from the guest receipt or workspace: {name}")
        with source.open("rb") as stream:
            digest = file_digest(stream, "sha256").hexdigest()
        if digest != recorded[name]:
            raise ValueError(f"Component source changed since the guest build: {name}")


def read_guest_receipt(payload: bytes) -> dict:
    """🧾️ Admit a release receipt for the linked Block component."""
    guest = json.loads(payload)
    required = {
        "schema": "semio.plugin.component-receipt/v1",
        "pluginId": "block",
        "packageId": "semio:block",
        "profile": "release",
        "target": "wasm32-wasip2",
    }
    for key, value in required.items():
        if guest.get(key) != value:
            raise ValueError(f"Unexpected Block guest receipt {key}")
    for key in ("wasmSha256", "sourceTreeDigest"):
        if not re.fullmatch(r"[a-f0-9]{64}", guest.get(key, "")):
            raise ValueError(f"Missing Block guest receipt digest {key}")
    return guest


def open_managed_log(log: Path):
    """📒️ Read a managed output stream before or after retention compresses it."""
    if log.suffix != ".gz":
        try:
            return log.open(encoding="utf-8", errors="replace")
        except FileNotFoundError:
            log = log.with_name(log.name + ".gz")
    return gzip.open(log, "rt", encoding="utf-8", errors="replace")


def read_browser_builds(log: Path, products: Path = BROWSER_PRODUCTS, *, requested) -> dict:
    """🧩️ Read browser generations reported by the selected managed run."""
    variants = {f"os-dev:{variant}:react": variant for variant in requested}
    products = products.resolve(strict=True)
    generations = {}
    with open_managed_log(log) as stream:
        for line in stream:
            if not line.startswith('{"browserArtifact":'):
                continue
            receipt = json.loads(line)["browserArtifact"]
            if not isinstance(receipt, dict) or receipt.get("version") != 1:
                raise ValueError("Invalid browser publication receipt")
            variant = variants.get(receipt.get("owner"))
            if variant not in variants.values() or variant in generations:
                raise ValueError("Unexpected or repeated browser publication")
            raw_path = receipt.get("path")
            if not isinstance(raw_path, str) or not Path(raw_path).is_absolute():
                raise ValueError("Puzzle browser publication must name an absolute product path")
            path = Path(raw_path).resolve()
            if path == products or not path.is_relative_to(products):
                raise ValueError("Puzzle browser publication escaped the managed products")
            generations[variant] = receipt
    if set(generations) != set(variants.values()):
        raise ValueError("The managed run did not attest all requested browser products")
    return generations


def browser_relative_path(name):
    """🗂️ Parse one portable path from an authored browser artifact roster."""
    if not isinstance(name, str) or not name or "\\" in name:
        raise ValueError(f"Invalid browser artifact path {name}")
    relative = PurePosixPath(name)
    if relative.is_absolute() or PureWindowsPath(name).drive or not relative.parts or ".." in relative.parts or relative.as_posix() != name:
        raise ValueError(f"Invalid browser artifact path {name}")
    return relative


def snapshot_browser_builds(generations: dict, directory: Path, component_receipt: Path) -> dict[str, Path]:
    """📸️ Give each mounted consumer a private copy of its attested bytes."""
    directory.mkdir()
    copies = {}
    for variant, generation in generations.items():
        source = Path(generation["path"]).resolve(strict=True)
        candidate = directory / variant
        candidate.mkdir()
        for claim in generation["files"]:
            relative = browser_relative_path(claim["path"])
            original = source / relative
            copy = candidate / relative
            if len(str(copy).encode("utf-16-le")) // 2 > 256:
                raise ValueError(f"{variant} browser artifact path exceeds 256 characters: {relative}")
            if original.resolve(strict=True) != original or not original.is_file() or copy.exists():
                raise ValueError(f"Unexpected {variant} browser artifact file {relative}")
            copy.parent.mkdir(parents=True, exist_ok=True)
            copyfile(original, copy)
        browser_artifact_digest(candidate, variant, component_receipt, generation)
        copies[variant] = candidate
    return copies


def match_browser_generation(variant, digests, generation):
    """🔏️ Compare the measured roster with the producer's exact file claims."""
    if (generation.get("version"), generation.get("owner")) != (1, f"os-dev:{variant}:react"):
        raise ValueError(f"{variant} has an unexpected producer generation")
    files = generation.get("files")
    if not isinstance(files, list) or not all(isinstance(file, dict) for file in files):
        raise ValueError(f"{variant} has invalid producer file claims")
    expected = {name: (extent, digest) for name, extent, digest in digests}
    for file in files:
        name, extent, digest = file.get("path"), file.get("bytes"), file.get("sha256")
        if not isinstance(name, str) or type(extent) is not int or expected.pop(name, None) != (extent, digest):
            raise ValueError(f"{variant} differs from its producer generation at {name}")
    if expected:
        raise ValueError(f"{variant} producer generation omitted served files")


def browser_artifact_digest(candidate: Path, variant: str, component_receipt: Path, generation: dict | None = None) -> str:
    """🌐️ Measure the complete published consumer under its authored file roster."""
    root = candidate.resolve(strict=True)
    site = root / ".semio-site.json"
    published = site.is_file()
    manifest = (site if published else root / ".semio-artifact.json").read_bytes()
    receipt = json.loads(manifest)
    if receipt.get("version") != 1 or (not published and receipt.get("owner") != f"os-dev:{variant}:react"):
        raise ValueError(f"{variant} has an unexpected browser artifact owner or version")
    files = receipt.get("files")
    if not isinstance(files, list) or not files:
        raise ValueError(f"{variant} has no declared browser artifact files")
    seen = set()
    digests = []
    for entry in files:
        if published and not isinstance(entry, dict):
            raise ValueError(f"{variant} has an invalid published browser artifact entry")
        name = entry.get("path") if published else entry
        relative = browser_relative_path(name)
        if name in seen:
            raise ValueError(f"{variant} has a repeated browser artifact file {name}")
        seen.add(name)
        path = (root / relative).resolve(strict=True)
        if not path.is_relative_to(root) or not path.is_file():
            raise ValueError(f"{variant} browser artifact file escaped its product {name}")
        with path.open("rb") as stream:
            before = os.fstat(stream.fileno())
            digest = file_digest(stream, "sha256").hexdigest()
            after = os.fstat(stream.fileno())
        extent = after.st_size
        if (before.st_size, before.st_mtime_ns) != (extent, after.st_mtime_ns):
            raise ValueError(f"{variant} browser artifact file changed while being measured {name}")
        if published and (entry.get("bytes"), entry.get("sha256")) != (extent, digest):
            raise ValueError(f"{variant} browser artifact file differs from its publication {name}")
        digests.append((name, extent, digest))
    if component_receipt.as_posix() not in seen:
        raise ValueError(f"{variant} browser artifact has no declared component receipt")
    if generation is not None:
        if published:
            raise ValueError(f"{variant} managed generation must retain its raw browser marker")
        marker = (".semio-artifact.json", len(manifest), sha256(manifest).hexdigest())
        match_browser_generation(variant, [marker, *digests], generation)
    return sha256(manifest + json.dumps(sorted(digests), ensure_ascii=False).encode()).hexdigest()


def verify_puzzle_receipts(
    candidates: dict[str, Path], expected: bytes, generations: dict | None = None, *, source_workspace: Path | None = None,
) -> dict[str, str]:
    """🧩 Bind mounted consumer guests to the same managed Puzzle release."""
    receipt = json.loads(expected)
    required = {
        "schema": "semio.plugin.component-receipt/v1",
        "pluginId": "puzzle",
        "packageId": "semio:puzzle",
        "profile": "release",
        "target": "wasm32-wasip2",
    }
    for key, value in required.items():
        if receipt.get(key) != value:
            raise ValueError(f"Unexpected Puzzle guest receipt {key}")
    for key in ("wasmSha256", "sourceTreeDigest"):
        if not re.fullmatch(r"[a-f0-9]{64}", receipt.get(key, "")):
            raise ValueError(f"Missing Puzzle guest receipt digest {key}")
    for variant, candidate in candidates.items():
        module = candidate / PUZZLE_MODULE
        if (module / "🧾️receipt.json").read_bytes() != expected:
            raise ValueError(f"{variant} does not contain the pinned Puzzle release")
        if source_workspace is not None:
            verify_guest_source_cut(module / "🧾️sources.json", receipt["sourceTreeDigest"], source_workspace, PUZZLE_HANDOFF_INPUTS[variant])
    if generations is not None and set(generations) != set(candidates):
        raise ValueError("Mounted Puzzle consumers must match the producer roster")
    return {variant: browser_artifact_digest(candidate, variant, PUZZLE_MODULE / "🧾️receipt.json", generations[variant] if generations else None)
            for variant, candidate in candidates.items()}


def browser_witness_rows(rows: object, limit: int | None = None) -> dict[str, tuple[int, str]]:
    """📑️ Parse uniquely owned browser inputs or assets."""
    if not isinstance(rows, list) or (limit is not None and len(rows) > limit):
        raise ValueError("Invalid browser witness roster")
    result = {}
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"path", "bytes", "sha256"}:
            raise ValueError("Invalid browser witness row")
        name, extent, digest = row["path"], row["bytes"], row["sha256"]
        browser_relative_path(name)
        if name in result or type(extent) is not int or extent < 0 or not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest):
            raise ValueError(f"Invalid browser witness row {name}")
        result[name] = (extent, digest)
    return result


def same_browser_witness_file(root: Path, name: str, expected: tuple[int, str]) -> bool:
    """🔍️ Read an ordinary candidate or workspace file at its declared path."""
    path = root / browser_relative_path(name)
    if path.resolve() != path or not path.is_file():
        return False
    with path.open("rb") as stream:
        before = os.fstat(stream.fileno())
        if before.st_size != expected[0]:
            return False
        digest = file_digest(stream, "sha256").hexdigest()
        after = os.fstat(stream.fileno())
    return (after.st_size, digest) == expected and before.st_mtime_ns == after.st_mtime_ns


def verify_block_browser_source_cut(candidate: Path, workspace: Path, required: tuple[str, ...] | None = None, *, generation: dict | None = None) -> None:
    """🧾️ Match owned React inputs and assets to their managed browser build and Pages receipt."""
    root, workspace = candidate.resolve(strict=True), workspace.resolve(strict=True)
    contract = json.loads((workspace / BLOCK_BROWSER_CONTRACT).read_bytes()) if required is None else None
    if contract is not None:
        required = tuple(contract["inputs"])
    owner = contract["owner"] if contract is not None else "os-dev:block2d:react"
    receipt = generation if generation is not None else json.loads((root / ".semio-site.json").read_bytes())
    if not isinstance(receipt, dict) or receipt.get("version") != 1 or (generation is not None and receipt.get("owner") != owner):
        raise ValueError("Invalid Block browser receipt for the Vite source witness")
    issued = browser_witness_rows(receipt.get("files"))
    name = BLOCK_BROWSER_WITNESS
    path = root / name
    claim = issued.get(name)
    if claim is None or path.resolve() != path or not path.is_file():
        raise ValueError("The Vite source witness was not issued with the Block browser artifact")
    if type(claim[0]) is not int or not 0 < claim[0] <= 4_194_304:
        raise ValueError("Invalid Block Vite source witness size")
    with path.open("rb") as stream:
        body = stream.read(claim[0] + 1)
    if (len(body), sha256(body).hexdigest()) != claim:
        raise ValueError("The Block Vite source witness differs from the issued artifact")
    witness = json.loads(body)
    if not isinstance(witness, dict) or set(witness) != {"version", "owner", "inputs", "outputs", "startup"} or (witness["version"], witness["owner"]) != (2, owner):
        raise ValueError("Invalid Block Vite source witness")
    inputs = browser_witness_rows(witness["inputs"], 4096)
    for name in required:
        if name not in inputs:
            raise ValueError(f"The Vite source witness omits required browser input {name}")
        if not same_browser_witness_file(workspace, name, inputs[name]):
            raise ValueError(f"Block browser source changed since Vite consumed it: {name}")
    outputs = browser_witness_rows(witness["outputs"], 2048)
    if not outputs or outputs != {name: claim for name, claim in issued.items() if name.startswith("assets/")}:
        raise ValueError("The Block Vite witness differs from the issued asset roster")
    startup = witness["startup"]
    if not isinstance(startup, list) or not startup or any(not isinstance(name, str) or name not in outputs for name in startup) or len(set(startup)) != len(startup):
        raise ValueError("Invalid Block Vite startup assets")
    for name, claim in outputs.items():
        if not same_browser_witness_file(root, name, claim):
            raise ValueError(f"Block browser asset differs from the Vite witness: {name}")


def stage_block_browser(expected: bytes, destination: Path, environment: dict, shell_run: str | None = None) -> None:
    """🏗️ Publish only the exact Block browser generation reported by the managed builder."""
    variant = "block2d"
    component_receipt = BLOCK_MODULE / "🧾️receipt.json"
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="b-", dir=generated) as folder:
        scratch = Path(folder)
        generations = None
        if shell_run:
            run = Path(".cache/f/runs") / shell_run / "run.json"
            wait_for_build(run, timeout=7200)
            previous = read_browser_builds(run.with_name("output.log"), requested=(variant,))
            browser = Path(previous[variant]["path"])
            guest = browser / component_receipt
            if guest.is_file() and guest.read_bytes() == expected:
                try:
                    verify_block_browser_source_cut(browser, Path.cwd(), generation=previous[variant])
                except (OSError, ValueError) as error:
                    print(f"Building the current Block browser sources because the earlier output cannot be reused: {error}", flush=True)
                else:
                    generations = previous
        if generations is None:
            log = scratch / "output.log"
            command = ["repo", "./📜️script.ts", "dev", "browser-build", variant, "release"]
            with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace") as process, log.open("w", encoding="utf-8") as output:
                for line in process.stdout:
                    print(line, end="", flush=True)
                    if line.startswith('{"browserArtifact":'):
                        output.write(line)
                if process.wait():
                    raise subprocess.CalledProcessError(process.returncode, command)
            generations = read_browser_builds(log, requested=(variant,))
        copied = snapshot_browser_builds(generations, scratch / "r", component_receipt)[variant]
        if (copied / component_receipt).read_bytes() != expected:
            raise RuntimeError("The reported browser assembly did not retain the exact Block guest")
        verify_block_browser_source_cut(copied, Path.cwd(), generation=generations[variant])
        subprocess.run([
            "repo", SITE_SCRIPT, "publish", "--build", str(copied),
            "--contribution", "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json",
            "--variants", "block2d,block3d,block5d", "--destination", str(destination),
        ], env=environment, check=True)


def core_chunks(candidate: Path, path: str, routes: dict):
    """🧩️ Read the same gzip bytes from a direct or parted site route."""
    route = routes.get(path)
    if route is None:
        with (candidate / path).open("rb") as stream:
            yield from iter(lambda: stream.read(1024 * 1024), b"")
        return
    encoded = sha256()
    total = 0
    for part in route["parts"]:
        name = part["path"].lstrip("/")
        match = re.fullmatch(r"semio-parts/([a-f0-9]{64})\.gzpart", name)
        if match is None:
            raise ValueError(f"Invalid Block core part path {name}")
        part_digest = sha256()
        size = 0
        with (candidate / name).open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                part_digest.update(chunk)
                encoded.update(chunk)
                size += len(chunk)
                yield chunk
        if size != part["bytes"] or part_digest.hexdigest() != match[1]:
            raise ValueError(f"Block core part integrity mismatch {name}")
        total += size
    if (total, encoded.hexdigest()) != (route["bytes"], route["sha256"]):
        raise ValueError(f"Block core route integrity mismatch {path}")


def verify_guest(candidate: Path, expected_payload: bytes) -> dict:
    """🔗️ Bind the linked guest receipt to the published Wasm core bytes."""
    expected = read_guest_receipt(expected_payload)
    module = candidate / BLOCK_MODULE
    if (module / "🧾️receipt.json").read_bytes() != expected_payload:
        raise ValueError("Candidate Block component receipt differs from the expected linked guest")
    transpile = json.loads((module / "🧾️transpile.json").read_bytes())
    if (transpile["profile"], transpile["componentReceiptSha256"], transpile["rawComponentSha256"]) != (
        "release", sha256(expected_payload).hexdigest(), expected["wasmSha256"]
    ):
        raise ValueError("Candidate Block transpile receipt belongs to a different linked guest")
    routes_path = candidate / "semio-site.json"
    routes = {
        unquote(route["path"]).lstrip("/"): route
        for route in json.loads(routes_path.read_bytes())["files"]
    } if routes_path.exists() else {}
    core_pattern = r"semio_hub_block_component\.core[0-9]*\.wasm"
    if transpile.get("optimization") == "omitted":
        if transpile["optimized"]:
            raise ValueError("Candidate Block transpile receipt records conflicting optimization")
        cores = [
            (entry["path"], entry)
            for entry in transpile["transpile"]["files"]
            if re.fullmatch(core_pattern, entry["path"])
        ]
    else:
        cores = []
        for entry in transpile["optimized"]:
            member, = entry["observation"]["files"]
            cores.append((entry["core"], member))
    names = [name for name, _ in cores]
    if "semio_hub_block_component.core.wasm" not in names or len(set(names)) != len(names):
        raise ValueError("Candidate Block transpile receipt has missing or duplicate cores")
    for name, member in cores:
        if not re.fullmatch(core_pattern, name):
            raise ValueError(f"Invalid Block core path {name}")
        observed = sha256()
        size = 0
        decoder = zlib.decompressobj(wbits=31)
        for chunk in core_chunks(candidate, (BLOCK_MODULE / (name + ".gz.bin")).as_posix(), routes):
            while chunk:
                data = decoder.decompress(chunk, 1024 * 1024)
                size += len(data)
                if size > member["bytes"] or decoder.unused_data:
                    raise ValueError(f"Block core gzip extent mismatch {name}")
                observed.update(data)
                chunk = decoder.unconsumed_tail
        if not decoder.eof or (size, observed.hexdigest()) != (member["bytes"], member["sha256"]):
            raise ValueError(f"Block core digest mismatch {name}")
    return {"wasmSha256": expected["wasmSha256"], "sourceTreeDigest": expected["sourceTreeDigest"], "cores": len(cores), "coreSha256": [member["sha256"] for _, member in cores]}


def verify_block_picker_capability(descriptor: dict, kind: str) -> None:
    """🪪️ Require the exact signed Block editor picker addresses in a capability table."""
    owners = {(f"s.block.{variant}@1/*#editor", f"{variant}-world", "openImportBrep") for variant in ("block3d", "block5d")}
    if kind == "pickerCustodyReceipts":
        owners.add(("s.block.block5d@1/*#editor", "block5d-board", "openImportBrep"))
    fields = {"version", "appId", "windowKindId", "actionId"}
    rows = descriptor.get(kind)
    if not isinstance(rows, list) or not 1 <= len(rows) <= 64:
        raise ValueError(f"Block descriptor has no valid {kind} capability table")
    seen = set()
    for row in rows:
        if not isinstance(row, dict) or row.keys() != fields or type(row["version"]) is not int or row["version"] != 1:
            raise ValueError(f"Invalid Block {kind} capability")
        address = tuple(row[name] for name in ("appId", "windowKindId", "actionId"))
        if any(not isinstance(part, str) or not part for part in address) or address in seen:
            raise ValueError(f"Invalid or duplicate Block {kind} address")
        seen.add(address)
    if not owners <= seen:
        raise ValueError(f"Block 3D or 5D picker is absent from {kind}")


def verify_exchange_descriptor(candidate: Path, *, require_raw_picker: bool = False) -> None:
    """🧩️ Reject a release that omits its mesh, original BRep or Puzzle exchange entry points."""
    descriptor = json.loads((candidate / BLOCK_MODULE / "🔣️.json").read_bytes())
    if require_raw_picker:
        verify_block_picker_capability(descriptor, "pickerCustodyReceipts")
    apps = {app["id"]: app for app in descriptor["manifest"]["apps"]}
    required = {"openImportMesh", "exportPuzzleCatalog"}
    for variant in ("block3d", "block5d"):
        editor = apps.get(f"s.block.{variant}@1/*#editor", {})
        declared_commands = editor.get("commands", [])
        commands = {command["id"]: command for command in declared_commands if command.get("inPalette")}
        if require_raw_picker:
            if commands.get("openImportBrep", {}).get("requiredHostIngress") != "original-media":
                raise ValueError(f"{variant} release omits the capability-gated original BRep picker")
            imports = [command for command in declared_commands if command.get("id") == "importMesh"]
            if len(imports) != 1:
                raise ValueError(f"{variant} release must declare one importMesh command")
            for marker in ("fileModelSetAsGlb", "fileObjSetAsGlb"):
                matches = [argument for argument in imports[0].get("args", []) if argument.get("id") == marker]
                if len(matches) != 1 or matches[0].get("presentation", {}).get("kind") != "hidden":
                    raise ValueError(f"{variant} release must declare one hidden {marker} on importMesh")
            export = commands.get("exportBrepSource", {})
            if not any(
                argument.get("id") == "retainedByteRangeTransport"
                and argument.get("presentation", {}).get("kind") == "hidden"
                and argument.get("schema", {}).get("kind") == "string"
                and argument.get("required") is False
                for argument in export.get("args", [])
            ):
                raise ValueError(f"{variant} release omits the retained original BRep export transport")
        if missing := required - commands.keys():
            raise ValueError(f"{variant} release omits exchange commands: {', '.join(sorted(missing))}")


def wait_for_builds(runs: list[Path], timeout: int) -> None:
    """⏳ Wait for all admitted builds and surface any terminal refusal immediately."""
    deadline = monotonic() + timeout
    pending = dict.fromkeys(runs)
    while pending and monotonic() < deadline:
        for run in tuple(pending):
            status = json.loads(run.read_bytes())
            log = run.with_name("output.log")
            if status["state"] == "finished":
                diagnostics = log.read_text(errors="replace")
                terminal_errors = ("error: could not compile", "error: build failed", "failed to build component")
                if status["exitCode"] != 0 or any(error in diagnostics for error in terminal_errors):
                    raise RuntimeError(f"Managed build failed. See {log}")
                del pending[run]
            elif status["state"] in {"failed", "cancelled", "abandoned"}:
                reason = status.get("reason")
                detail = f" ({reason})" if reason else ""
                raise RuntimeError(f"Managed build {status['state']}{detail}. See {log}")
            elif status["state"] != "running":
                raise RuntimeError(f"Unexpected managed build state {status['state']} in {run}")
        if pending:
            sleep(15)
    if pending:
        logs = ", ".join(str(run.with_name("output.log")) for run in pending)
        raise TimeoutError(f"Managed builds are still running. See {logs}")


SIGNED_PROTOCOL_SOURCES = {
    "pin": "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json",
    "TypeScript": "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts",
    "Rust": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs",
    "schema": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧬️schema/🔣️.json",
    "vectors": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧪️tests/🔣️.json",
    "action schema": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "action vectors": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json",
}


def signed_protocol_sources(workspace: Path) -> dict[str, bytes]:
    """📂 Read the authoritative app-channel and signed handoff sources."""
    return {name: (workspace / path).read_bytes() for name, path in SIGNED_PROTOCOL_SOURCES.items()}


def signed_owner_versions(node):
    """🔎 Walk JSON objects and arrays to locate declarations on nested signed owners."""
    if isinstance(node, dict):
        for key, value in node.items():
            if key == "appChannelVersion":
                yield value
            else:
                yield from signed_owner_versions(value)
    elif isinstance(node, list):
        for value in node:
            yield from signed_owner_versions(value)


def check_signed_protocol(sources: dict[str, bytes], expected: dict[str, str] | None = None) -> dict[str, str]:
    """🔏 Require both hosts and every signed owner version to match the channel pin."""
    version = json.loads(sources["pin"])["channelVersion"]
    if type(version) is not int or not 1 <= version <= 0xFFFFFFFF:
        raise ValueError(f"Invalid app-channel pin {version!r}")
    for host, declaration in (
        ("TypeScript", rb"^export const APP_CHANNEL_VERSION = ([0-9]+);\r?$"),
        ("Rust", rb"^pub const CHANNEL_VERSION: u32 = ([0-9]+);\r?$"),
    ):
        matches = re.findall(declaration, sources[host], re.MULTILINE)
        if len(matches) != 1 or int(matches[0]) != version:
            raise ValueError(f"Signed protocol {host} declaration must uniquely match pin {version}")
    owner = json.loads(sources["schema"])["properties"]["owner"]["properties"]["appChannelVersion"]
    if type(owner["const"]) is not int or owner["const"] != version:
        raise ValueError(f"Signed protocol schema must match pin {version}, found {owner['const']!r}")
    vectors = json.loads(sources["vectors"])
    if not isinstance(vectors, list) or not vectors:
        raise ValueError("Signed protocol vectors must be a nonempty array")
    for index, vector in enumerate(vectors):
        actual = vector["owner"]["appChannelVersion"]
        if type(actual) is not int or actual != version:
            raise ValueError(f"Signed protocol vectors row {index} must match pin {version}, found {actual!r}")
    action_schema = json.loads(sources["action schema"])
    action_owner = action_schema["definitions"]["owner"]["properties"]["appChannelVersion"]
    owner_reference = {"$ref": "#/definitions/owner/properties/appChannelVersion"}
    for declaration in signed_owner_versions(action_schema):
        if declaration is not action_owner and declaration == owner_reference:
            continue
        actual = declaration.get("const") if isinstance(declaration, dict) else None
        if type(actual) is not int or actual != version:
            raise ValueError(f"Signed protocol action schema must match pin {version}, found {declaration!r}")
    action_versions = list(signed_owner_versions(json.loads(sources["action vectors"])))
    if not action_versions or any(type(actual) is not int or actual != version for actual in action_versions):
        raise ValueError(f"Signed protocol action vectors must all match pin {version}")
    witness = {name: sha256(content).hexdigest() for name, content in sources.items()}
    if expected is not None and witness != expected:
        changed = ", ".join(sorted(name for name in witness.keys() | expected.keys() if witness.get(name) != expected.get(name)))
        raise ValueError(f"Signed protocol sources changed during release verification: {changed}")
    return witness


def verify_signed_protocol(workspace: Path, expected: dict[str, str] | None = None) -> dict[str, str]:
    """🧾 Verify the live signed wire agreement and an optional previously read witness."""
    return check_signed_protocol(signed_protocol_sources(workspace), expected)


def wait_for_build(run: Path, timeout: int) -> None:
    """🧾️ Wait for one receipt through the common build reader."""
    wait_for_builds([run], timeout)


def main() -> None:
    """📦️ Publish a staged candidate and exercise the real Archive and World routes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--component-receipt", type=Path, required=True)
    parser.add_argument("--previous-guest-sha", help="Refuse a linked guest with the previously delivered Wasm digest.")
    parser.add_argument("--shell-run", help="Wait for this existing browser build before starting another browser build.")
    parser.add_argument("--promote-to", type=Path, help="Install the receipt-pinned site after all browser checks pass.")
    parser.add_argument("--expected-destination-receipt", help="Require a specific installed site receipt SHA-256 or an absent receipt before promotion.")
    parser.add_argument("--brep-through-hole-carrier", type=Path, help="Also verify a native-generated perforated solid in the mounted Block picker.")
    parser.add_argument("--brep-periodic-carrier", type=Path, help="Also verify a native-generated closed cylinder in the mounted Block picker.")
    parser.add_argument("--brep-sphere-carrier", type=Path, help="Also verify a native-generated closed sphere in the mounted Block picker.")
    parser.add_argument("--brep-open-face-carrier", type=Path, help="Also verify a native-generated planar face in the mounted Block picker.")
    parser.add_argument("--puzzle-candidate", type=Path, help="Include the mounted Puzzle 5D consumer in the catalog ZIP check.")
    parser.add_argument("--puzzle2d-candidate", type=Path, help="Include the mounted Puzzle 2D consumer in the catalog check.")
    parser.add_argument("--puzzle3d-candidate", type=Path, help="Include the mounted Puzzle 3D consumer in the catalog file check.")
    parser.add_argument("--puzzle-run-log", type=Path, help="Pin Puzzle to the managed producer output.")
    parser.add_argument("--puzzle-browser-digests", help="Pin the complete mounted Puzzle artifacts to the handoff digests as JSON.")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--guest-run")
    mode.add_argument("--verify-existing", type=Path)
    mode.add_argument("--staged", type=Path, help="Run the full browser release checks against an already assembled candidate.")
    mode.add_argument("--candidate-name")
    args = parser.parse_args()
    if any(value is not None and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]*", value) for value in (args.guest_run, args.candidate_name, args.shell_run)):
        parser.error("Use a single candidate or run identifier")
    if args.previous_guest_sha and not re.fullmatch(r"[0-9a-f]{64}", args.previous_guest_sha):
        parser.error("Use a SHA-256 digest for --previous-guest-sha")
    if args.expected_destination_receipt is not None and (
        args.promote_to is None or not re.fullmatch(r"[0-9a-f]{64}|absent", args.expected_destination_receipt)
    ):
        parser.error("--expected-destination-receipt requires --promote-to and a SHA-256 digest or absent")
    destination_receipt = args.promote_to / ".semio-site.json" if args.promote_to else None
    installed_before = destination_receipt.read_bytes() if destination_receipt and destination_receipt.is_file() else None
    destination_pin = sha256(installed_before).hexdigest() if installed_before is not None else "absent"
    if args.expected_destination_receipt is not None and args.expected_destination_receipt != destination_pin:
        raise RuntimeError("The destination received another publication before browser verification")
    puzzle_candidates = {
        variant: path
        for variant, path in (("puzzle2d", args.puzzle2d_candidate), ("puzzle3d", args.puzzle3d_candidate), ("puzzle5d", args.puzzle_candidate))
        if path is not None
    }
    if args.promote_to and set(puzzle_candidates) != {"puzzle2d", "puzzle3d", "puzzle5d"}:
        parser.error("--promote-to requires Puzzle2D, Puzzle3D and Puzzle5D consumer candidates")
    if args.puzzle_run_log and not {"puzzle3d", "puzzle5d"} <= puzzle_candidates.keys():
        parser.error("--puzzle-run-log requires both Puzzle consumer candidates")
    expected_browser_digests = json.loads(args.puzzle_browser_digests) if args.puzzle_browser_digests else None
    if expected_browser_digests is not None and (not isinstance(expected_browser_digests, dict) or set(expected_browser_digests) != set(puzzle_candidates)):
        parser.error("--puzzle-browser-digests must name each Puzzle candidate")
    workspace = Path.cwd()
    protocol = verify_signed_protocol(workspace) if not args.verify_existing and (not args.staged or args.promote_to) else None
    if args.guest_run:
        print(f"Waiting for Block guest build {args.guest_run}", flush=True)
        wait_for_build(Path(".cache/f/runs") / args.guest_run / "run.json", timeout=7200)
    expected_payload = args.component_receipt.read_bytes()
    expected = read_guest_receipt(expected_payload)
    if expected["wasmSha256"] == args.previous_guest_sha:
        raise ValueError("The published Block guest still has the previous Wasm digest")
    carriers = {
        "SEMIO_BREP_THROUGH_HOLE_CARRIER": args.brep_through_hole_carrier,
        "SEMIO_BREP_PERIODIC_CARRIER": args.brep_periodic_carrier,
        "SEMIO_BREP_SPHERE_CARRIER": args.brep_sphere_carrier,
        "SEMIO_BREP_OPEN_FACE_CARRIER": args.brep_open_face_carrier,
    }
    if args.promote_to and not all(carriers.values()):
        parser.error("--promote-to requires the native through-hole, periodic cylinder, sphere and open-face carriers")
    if args.verify_existing and (puzzle_candidates or args.shell_run or args.promote_to or any(carriers.values())):
        parser.error("Browser fixture options require a browser release check")
    if args.verify_existing:
        print(json.dumps(verify_guest(args.verify_existing, expected_payload)), flush=True)
        return
    puzzle_release = None
    puzzle_browser_digests = {}
    puzzle_source_workspace = Path.cwd() if args.promote_to else None
    puzzle_generations = read_browser_builds(args.puzzle_run_log, requested=tuple(puzzle_candidates)) if args.puzzle_run_log else None
    if puzzle_candidates:
        pinned_receipt = puzzle_candidates["puzzle3d"] / PUZZLE_MODULE / "🧾️receipt.json" if puzzle_generations else PUZZLE_RELEASE_RECEIPT
        puzzle_release = pinned_receipt.read_bytes()
        puzzle_browser_digests = verify_puzzle_receipts(puzzle_candidates, puzzle_release, puzzle_generations, source_workspace=puzzle_source_workspace)
        if expected_browser_digests is not None and puzzle_browser_digests != expected_browser_digests:
            raise ValueError("The Puzzle browser products differ from the mounted handoff")
    if args.staged and args.shell_run:
        parser.error("--staged already contains the browser build")
    carriers = {variable: path.resolve(strict=True) if path else None for variable, path in carriers.items()}
    brep_environment = {**dict.fromkeys(carriers, ""), "SEMIO_BREP_IMPORT_GLB": "", "SEMIO_BREP_DROP": ""}
    ticket = Path(__file__).parent
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    environment.pop("SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET", None)
    environment.pop("SEMIO_BREP_RAW_OFFLINE", None)
    environment.pop("SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW", None)
    environment.pop("SEMIO_RETAINED_BREP_BLOCK_VARIANT", None)
    environment.pop("SEMIO_RETAINED_BREP_REOPEN", None)
    if protocol is not None:
        verify_signed_protocol(workspace, protocol)
    if args.staged:
        candidate = args.staged.resolve(strict=True)
    else:
        name = args.guest_run or args.candidate_name
        candidate = ticket / "🗑️generated" / ("s-" + sha256(name.encode()).hexdigest()[:10])
        if candidate.exists():
            raise FileExistsError(candidate)
        print(f"Building Pages for Block guest {expected['wasmSha256']}", flush=True)

        stage_block_browser(expected_payload, candidate, environment, args.shell_run)

    linked_guest = verify_guest(candidate, expected_payload)
    if protocol is not None:
        verify_signed_protocol(workspace, protocol)
    verify_exchange_descriptor(candidate, require_raw_picker=True)
    source_provenance = candidate / BLOCK_MODULE / "🧾️sources.json"
    if args.promote_to or not args.staged:
        verify_block_browser_source_cut(candidate, Path.cwd())
    if args.promote_to:
        verify_guest_source_cut(source_provenance, expected["sourceTreeDigest"], Path.cwd(), BLOCK_RELEASE_INPUTS)
    receipt_path = candidate / ".semio-site.json"
    receipt_sha = sha256(receipt_path.read_bytes()).hexdigest()

    verifier = ticket / "🐍️verify-pages-candidate.py"
    checks = [
        (["roles"], {"SEMIO_BLOCK_ROLE_VARIANT": "block3d", "SEMIO_CAPTURE_ROLE_ARCHIVE": "catalog"}),
        (["linked-grip"], {"SEMIO_EXPECT_LINKED_GRIP_COLOR": "1"}),
        (["world-menu"], {}),
        (["visual"], {}),
        (["block2d-exchange"], {}),
        (["site", "inspection", "persistence", "pick", "history", "folder-tabs", "route-interrupt"], {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1", "SEMIO_PERSISTENCE_EDIT_OFFLINE": "1"}),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_RAW_OFFLINE": "1", "SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW": "1"}),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_IMPORT_GLB": "1"}),
        (["retained-brep"], {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "0", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        (["retained-brep"], {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "1", "SEMIO_RETAINED_BREP_REOPEN": "1", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        (["retained-brep"], {"SEMIO_RETAINED_BREP_BLOCK_VARIANT": "block5d", "SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "1", "SEMIO_RETAINED_BREP_REOPEN": "1", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_DROP": "1"}),
        (["brep-5d-picker"], {"SEMIO_BREP_RAW_OFFLINE": "1", "SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW": "1", "SEMIO_BLOCK5D_BREP_PICKER": "1", "SEMIO_BLOCK5D_BREP_RETAINED_EXPORT": "1", "SEMIO_BLOCK5D_BREP_ERRORS": "1", "SEMIO_BLOCK5D_BREP_MOBILE": "1"}),
        (["puzzle3d-catalog"], {
            "SEMIO_EXPECT_PUZZLE3D_PORTABLE_CATALOG": "1",
            "SEMIO_PUZZLE3D_BASELINE_MESH_ONLY": "",
            "SEMIO_PUZZLE3D_CHECK_FIXTURE": "",
            "SEMIO_PUZZLE3D_PORTABLE_CONSUMER_ONLY": "",
            "SEMIO_PUZZLE3D_CDP_IMPORT_TRACE": "",
            "SEMIO_CLOSURE_ROSTER_BUNDLE": "",
        }),
        (["puzzle-catalog"], {"SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""}),
        (["puzzle-catalog-zip"], {"SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""}),
        (["stored-mesh"], {}),
        (["offline-mesh-export"], {}),
        (["interaction-performance", "startup-layout"], {"SEMIO_STARTUP_ROUTE": "block3d"}),
        (["startup-layout"], {"SEMIO_STARTUP_ROUTE": "block5d"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_REFUSE_WORLD_MESH": "1"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_CANCEL_WORLD_MESH": "1"}),
        (["world-mesh-progress"], {"SEMIO_STARTUP_ROUTE": "block3d"}),
        (["world-mesh-progress"], {"SEMIO_STARTUP_ROUTE": "block5d"}),
        *((["mesh"], {"SEMIO_MESH_PICK_FORMAT": name, "SEMIO_MESH_PICK_VARIANT": ""}) for name in ("stl", "glb", "gltf", "ply", "obj")),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "cancel-read"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "pending-preview"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "obj-companions"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "obj-rgb"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "obj-uv", "SEMIO_MESH_PICK_INCLUDE_PANEL": "1"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-files"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-textured"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-textured-drop"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-meshopt"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "ply", "SEMIO_MESH_PICK_VARIANT": "ply-rgb"}),
    ]
    if args.puzzle2d_candidate:
        checks.append((["block2d-puzzle2d"], {}))
    if args.puzzle3d_candidate:
        checks.append((["brep-3d-puzzle"], brep_environment))
    if args.puzzle_candidate:
        checks.append((["puzzle-streamed-stl"], {"SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""}))
        checks.append((["stored-mesh-catalog"], {"SEMIO_STORED_MESH_VARIANT": "large-catalog"}))
    if args.puzzle_candidate and args.puzzle3d_candidate:
        checks.append((["stored-mesh-catalog"], {"SEMIO_STORED_MESH_VARIANT": ""}))
        checks.append((["stored-mesh-catalog"], {"SEMIO_STORED_MESH_VARIANT": "textured-obj"}))
        checks.append((["placed-brep-puzzle"], {}))
    for variable, carrier in carriers.items():
        if carrier:
            checks.append((["brep-roundtrip"], {**brep_environment, variable: str(carrier)}))
    checked_browsers = [("chrome", scenarios, options) for scenarios, options in checks]
    if args.promote_to:
        checked_browsers.append(("webkit", ["persistence"], {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1"}))
    failed = []
    for browser, scenarios, options in checked_browsers:
        command = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(verifier), str(candidate), "--channel", browser]
        for scenario in scenarios:
            command.extend(("--scenario", scenario))
        if args.puzzle2d_candidate and "block2d-puzzle2d" in scenarios:
            command.extend(("--puzzle2d-candidate", str(args.puzzle2d_candidate)))
        if args.puzzle_candidate and {"brep-5d-picker", "puzzle-catalog-zip", "puzzle-streamed-stl", "stored-mesh-catalog", "placed-brep-puzzle"}.intersection(scenarios):
            command.extend(("--puzzle-candidate", str(args.puzzle_candidate)))
        if args.puzzle3d_candidate and {"puzzle3d-catalog", "brep-3d-puzzle", "stored-mesh-catalog", "placed-brep-puzzle"}.intersection(scenarios):
            command.extend(("--puzzle3d-candidate", str(args.puzzle3d_candidate)))
        status = subprocess.run(command, env={**environment, "SEMIO_REPO_SEAL": "sealed", **options}).returncode
        if status != 0:
            failed.append((browser, scenarios, options, status))
    verify_guest(candidate, expected_payload)
    print(json.dumps({"candidate": str(candidate), "guest": linked_guest, "puzzleCandidate": str(args.puzzle_candidate) if args.puzzle_candidate else None, "puzzle2dCandidate": str(args.puzzle2d_candidate) if args.puzzle2d_candidate else None, "puzzle3dCandidate": str(args.puzzle3d_candidate) if args.puzzle3d_candidate else None, "failed": failed}), flush=True)
    if failed:
        raise SystemExit(1)
    if destination_receipt is not None:
        probe = ticket / "🧪️guest-stack-peak.ts"
        for variant in ("block3d", "block5d"):
            subprocess.run(
                ["repo", "capacity", "run", "--memory=1536", "--cpu=2", "--", "repo", "tools", "exec", "--light", "bun", "--", str(probe), str(candidate), variant],
                env={**environment, "SEMIO_STACK_PROBE": "paint", "SEMIO_STACK_BREP": "1", "SEMIO_STACK_RECEIPT": str(receipt_path)},
                check=True,
            )
            report_path = ticket / "🗑️generated" / "guest-stack-peak" / f"{variant}-paint-{receipt_sha[:12]}.json"
            report = json.loads(report_path.read_bytes())
            evidence = report.get("brepEvidence", {}).get(variant, {})
            memories = evidence.get("measuredMemories", [])
            linked_peak = any(
                memory.get("digest") in linked_guest["coreSha256"]
                and 0 < memory["peak"] <= report["limit"] < memory["top"]
                for memory in memories
            )
            if report.get("receiptSha256") != receipt_sha or report.get("failures") or not linked_peak:
                raise RuntimeError(f"The {variant} stack measurement does not attest a verified Block core on this candidate")
    if sha256(receipt_path.read_bytes()).hexdigest() != receipt_sha:
        raise RuntimeError("The Pages receipt changed between browser checks")
    if puzzle_release is not None:
        if verify_puzzle_receipts(puzzle_candidates, puzzle_release, puzzle_generations, source_workspace=puzzle_source_workspace) != puzzle_browser_digests:
            raise RuntimeError("The exact mounted Puzzle browser products changed during verification")
        if pinned_receipt.read_bytes() != puzzle_release:
            raise RuntimeError("The pinned Puzzle release changed during browser verification")
    if protocol is not None:
        verify_signed_protocol(workspace, protocol)
    if destination_receipt is not None:
        verify_block_browser_source_cut(candidate, Path.cwd())
        verify_guest_source_cut(source_provenance, expected["sourceTreeDigest"], Path.cwd(), BLOCK_RELEASE_INPUTS)
        installed = destination_receipt.read_bytes() if destination_receipt.is_file() else None
        if installed != installed_before:
            raise RuntimeError("The destination received another publication during browser verification")
        if installed is None or sha256(installed).hexdigest() != receipt_sha:
            subprocess.run([
                "repo", SITE_SCRIPT, "promote", "--candidate", str(candidate),
                "--receipt-sha256", receipt_sha, "--destination", str(args.promote_to),
                "--expected-destination-receipt", destination_pin,
            ], env=environment, check=True)
        if sha256(destination_receipt.read_bytes()).hexdigest() != receipt_sha:
            raise RuntimeError("The installed Pages receipt differs from the verified candidate")


if __name__ == "__main__":
    main()
