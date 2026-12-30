"""🧪️ Assemble and test the next Block Pages candidate after the managed guest build."""

import argparse
from hashlib import file_digest, sha256
import json
import os
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
from shutil import copyfile
import subprocess
from time import monotonic, sleep
from urllib.parse import unquote
import zlib


BLOCK_MODULE = Path("🔌️plugin-modules/🧱️block")
PUZZLE_MODULE = Path("🔌️plugin-modules/🧩️puzzle")
PUZZLE_RELEASE_RECEIPT = Path(".cache/b/p/m/browser/release/modules/🧩️puzzle/🧾️receipt.json")
BROWSER_BUILD = Path(".cache/b/p/m/vite/release/a4b773f6957ff738/out")
SITE_SCRIPT = "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"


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


def read_puzzle_builds(log: Path, products: Path = BROWSER_BUILD.parent.parent, *, requested=("puzzle3d", "puzzle5d")) -> dict:
    """🧩️ Read browser generations reported by the selected managed run."""
    variants = {f"os-dev:{variant}:react": variant for variant in requested}
    products = products.resolve(strict=True)
    generations = {}
    with log.open(encoding="utf-8", errors="replace") as stream:
        for line in stream:
            if not line.startswith('{"browserArtifact":'):
                continue
            receipt = json.loads(line)["browserArtifact"]
            if not isinstance(receipt, dict) or receipt.get("version") != 1:
                raise ValueError("Invalid browser publication receipt")
            variant = variants.get(receipt.get("owner"))
            if variant not in variants.values() or variant in generations:
                raise ValueError("Unexpected or repeated Puzzle browser publication")
            raw_path = receipt.get("path")
            if not isinstance(raw_path, str) or not Path(raw_path).is_absolute():
                raise ValueError("Puzzle browser publication must name an absolute product path")
            path = Path(raw_path).resolve()
            if path == products or not path.is_relative_to(products):
                raise ValueError("Puzzle browser publication escaped the managed products")
            generations[variant] = receipt
    if set(generations) != set(variants.values()):
        raise ValueError("The managed Puzzle run did not attest all requested browser consumers")
    return generations


def browser_relative_path(name):
    """🗂️ Parse one portable path from an authored browser artifact roster."""
    if not isinstance(name, str) or not name or "\\" in name:
        raise ValueError(f"Invalid browser artifact path {name}")
    relative = PurePosixPath(name)
    if relative.is_absolute() or PureWindowsPath(name).drive or not relative.parts or ".." in relative.parts or relative.as_posix() != name:
        raise ValueError(f"Invalid browser artifact path {name}")
    return relative


def snapshot_puzzle_builds(generations: dict, directory: Path) -> dict[str, Path]:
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
        puzzle_browser_digest(candidate, variant, generation)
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


def puzzle_browser_digest(candidate: Path, variant: str, generation: dict | None = None) -> str:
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
    if (PUZZLE_MODULE / "🧾️receipt.json").as_posix() not in seen:
        raise ValueError(f"{variant} browser artifact has no declared Puzzle component receipt")
    if generation is not None:
        if published:
            raise ValueError(f"{variant} managed generation must retain its raw browser marker")
        marker = (".semio-artifact.json", len(manifest), sha256(manifest).hexdigest())
        match_browser_generation(variant, [marker, *digests], generation)
    return sha256(manifest + json.dumps(sorted(digests), ensure_ascii=False).encode()).hexdigest()


def verify_puzzle_receipts(candidates: dict[str, Path], expected: bytes, generations: dict | None = None) -> dict[str, str]:
    """🧩 Bind both mounted consumer guests to the same managed Puzzle release."""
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
        if (candidate / PUZZLE_MODULE / "🧾️receipt.json").read_bytes() != expected:
            raise ValueError(f"{variant} does not contain the pinned Puzzle release")
    if generations is not None and set(generations) != set(candidates):
        raise ValueError("Mounted Puzzle consumers must match the producer roster")
    return {variant: puzzle_browser_digest(candidate, variant, generations[variant] if generations else None)
            for variant, candidate in candidates.items()}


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


def verify_exchange_descriptor(candidate: Path, *, require_raw_picker: bool = False) -> None:
    """🧩️ Reject a release that omits its mesh, original BRep or Puzzle exchange entry points."""
    descriptor = json.loads((candidate / BLOCK_MODULE / "🔣️.json").read_bytes())
    apps = {app["id"]: app for app in descriptor["manifest"]["apps"]}
    required = {"openImportMesh", "exportPuzzleCatalog"}
    for variant in ("block3d", "block5d"):
        editor = apps.get(f"s.block.{variant}@1/*#editor", {})
        commands = {command["id"]: command for command in editor.get("commands", []) if command.get("inPalette")}
        if require_raw_picker:
            if commands.get("openImportBrep", {}).get("requiredHostIngress") != "original-media":
                raise ValueError(f"{variant} release omits the capability-gated original BRep picker")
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
    parser.add_argument("--brep-through-hole-carrier", type=Path, help="Also verify a native-generated perforated solid in the mounted Block picker.")
    parser.add_argument("--brep-periodic-carrier", type=Path, help="Also verify a native-generated closed cylinder in the mounted Block picker.")
    parser.add_argument("--brep-sphere-carrier", type=Path, help="Also verify a native-generated closed sphere in the mounted Block picker.")
    parser.add_argument("--brep-open-face-carrier", type=Path, help="Also verify a native-generated planar face in the mounted Block picker.")
    parser.add_argument("--puzzle-candidate", type=Path, help="Include the mounted Puzzle 5D consumer in the catalog ZIP check.")
    parser.add_argument("--puzzle3d-candidate", type=Path, help="Include the mounted Puzzle 3D consumer in the catalog file check.")
    parser.add_argument("--puzzle-run-log", type=Path, help="Pin Puzzle to the managed producer output.")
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
    puzzle_candidates = {
        variant: path
        for variant, path in (("puzzle3d", args.puzzle3d_candidate), ("puzzle5d", args.puzzle_candidate))
        if path is not None
    }
    if args.promote_to and len(puzzle_candidates) != 2:
        parser.error("--promote-to requires both Puzzle consumer candidates")
    if args.puzzle_run_log and len(puzzle_candidates) != 2:
        parser.error("--puzzle-run-log requires both Puzzle consumer candidates")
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
    if args.verify_existing and (args.puzzle_candidate or args.puzzle3d_candidate or args.shell_run or args.promote_to or any(carriers.values())):
        parser.error("Browser fixture options require a browser release check")
    if args.verify_existing:
        print(json.dumps(verify_guest(args.verify_existing, expected_payload)), flush=True)
        return
    puzzle_release = None
    puzzle_browser_digests = {}
    puzzle_generations = read_puzzle_builds(args.puzzle_run_log) if args.puzzle_run_log else None
    if puzzle_candidates:
        pinned_receipt = puzzle_candidates["puzzle3d"] / PUZZLE_MODULE / "🧾️receipt.json" if puzzle_generations else PUZZLE_RELEASE_RECEIPT
        puzzle_release = pinned_receipt.read_bytes()
        puzzle_browser_digests = verify_puzzle_receipts(puzzle_candidates, puzzle_release, puzzle_generations)
    if args.staged and args.shell_run:
        parser.error("--staged already contains the browser build")
    carriers = {variable: path.resolve(strict=True) if path else None for variable, path in carriers.items()}
    brep_environment = {**dict.fromkeys(carriers, ""), "SEMIO_BREP_IMPORT_GLB": "", "SEMIO_BREP_DROP": ""}
    ticket = Path(__file__).parent
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    environment.pop("SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET", None)
    if args.staged:
        candidate = args.staged.resolve(strict=True)
    else:
        name = args.guest_run or args.candidate_name
        candidate = ticket / "🗑️generated" / ("s-" + sha256(name.encode()).hexdigest()[:10])
        if candidate.exists():
            raise FileExistsError(candidate)
        print(f"Building Pages for Block guest {expected['wasmSha256']}", flush=True)

        if args.shell_run:
            wait_for_build(Path(".cache/f/runs") / args.shell_run / "run.json", timeout=7200)
        built_receipt = BROWSER_BUILD / BLOCK_MODULE / "🧾️receipt.json"
        if not args.shell_run or not built_receipt.is_file() or built_receipt.read_bytes() != expected_payload:
            subprocess.run(["repo", "./📜️script.ts", "dev", "browser-build", "block2d", "release"], env=environment, check=True)
        subprocess.run([
            "repo", SITE_SCRIPT, "publish", "--build", str(BROWSER_BUILD),
            "--contribution", "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json",
            "--variants", "block2d,block3d,block5d", "--destination", str(candidate),
        ], env=environment, check=True)

    linked_guest = verify_guest(candidate, expected_payload)
    verify_exchange_descriptor(candidate, require_raw_picker=True)
    receipt_path = candidate / ".semio-site.json"
    receipt_sha = sha256(receipt_path.read_bytes()).hexdigest()
    destination_receipt = args.promote_to / ".semio-site.json" if args.promote_to else None
    installed_before = destination_receipt.read_bytes() if destination_receipt and destination_receipt.is_file() else None

    verifier = ticket / "🐍️verify-pages-candidate.py"
    checks = [
        (["roles"], {"SEMIO_BLOCK_ROLE_VARIANT": "block3d", "SEMIO_CAPTURE_ROLE_ARCHIVE": "catalog"}),
        (["linked-grip"], {"SEMIO_EXPECT_LINKED_GRIP_COLOR": "1"}),
        (["world-menu"], {}),
        (["visual"], {}),
        (["block2d-exchange"], {}),
        (["site", "inspection", "persistence", "pick", "history", "folder-tabs", "route-interrupt"], {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1", "SEMIO_PERSISTENCE_EDIT_OFFLINE": "1"}),
        (["brep-roundtrip"], brep_environment),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_IMPORT_GLB": "1"}),
        (["retained-brep"], {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "0", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        (["retained-brep"], {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "1", "SEMIO_RETAINED_BREP_REOPEN": "1", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_DROP": "1"}),
        (["brep-5d-picker"], {"SEMIO_BLOCK5D_BREP_PICKER": "1", "SEMIO_BLOCK5D_BREP_RETAINED_EXPORT": "1", "SEMIO_BLOCK5D_BREP_ERRORS": "1", "SEMIO_BLOCK5D_BREP_MOBILE": "1"}),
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
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "obj-uv", "SEMIO_MESH_PICK_INCLUDE_PANEL": "1"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-files"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-textured"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-textured-drop"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "gltf", "SEMIO_MESH_PICK_VARIANT": "gltf-meshopt"}),
        (["mesh"], {"SEMIO_MESH_PICK_FORMAT": "ply", "SEMIO_MESH_PICK_VARIANT": "ply-rgb"}),
    ]
    if args.puzzle3d_candidate:
        checks.append((["brep-3d-puzzle"], brep_environment))
    if args.puzzle_candidate and args.puzzle3d_candidate:
        checks.append((["stored-mesh-catalog"], {}))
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
        if args.puzzle_candidate and {"brep-5d-picker", "puzzle-catalog-zip", "stored-mesh-catalog"}.intersection(scenarios):
            command.extend(("--puzzle-candidate", str(args.puzzle_candidate)))
        if args.puzzle3d_candidate and {"puzzle3d-catalog", "brep-3d-puzzle", "stored-mesh-catalog"}.intersection(scenarios):
            command.extend(("--puzzle3d-candidate", str(args.puzzle3d_candidate)))
        status = subprocess.run(command, env={**environment, "SEMIO_REPO_SEAL": "sealed", **options}).returncode
        if status != 0:
            failed.append((browser, scenarios, options, status))
    verify_guest(candidate, expected_payload)
    print(json.dumps({"candidate": str(candidate), "guest": linked_guest, "puzzleCandidate": str(args.puzzle_candidate) if args.puzzle_candidate else None, "puzzle3dCandidate": str(args.puzzle3d_candidate) if args.puzzle3d_candidate else None, "failed": failed}), flush=True)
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
        if verify_puzzle_receipts(puzzle_candidates, puzzle_release, puzzle_generations) != puzzle_browser_digests:
            raise RuntimeError("The exact mounted Puzzle browser products changed during verification")
        if pinned_receipt.read_bytes() != puzzle_release:
            raise RuntimeError("The pinned Puzzle release changed during browser verification")
    if destination_receipt is not None:
        installed = destination_receipt.read_bytes() if destination_receipt.is_file() else None
        if installed != installed_before:
            raise RuntimeError("The destination received another publication during browser verification")
        if installed is None or sha256(installed).hexdigest() != receipt_sha:
            subprocess.run([
                "repo", SITE_SCRIPT, "promote", "--candidate", str(candidate),
                "--receipt-sha256", receipt_sha, "--destination", str(args.promote_to),
            ], env=environment, check=True)
        if sha256(destination_receipt.read_bytes()).hexdigest() != receipt_sha:
            raise RuntimeError("The installed Pages receipt differs from the verified candidate")


if __name__ == "__main__":
    main()
