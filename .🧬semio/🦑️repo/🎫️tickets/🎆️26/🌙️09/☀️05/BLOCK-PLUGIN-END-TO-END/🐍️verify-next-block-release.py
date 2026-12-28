"""🧪️ Assemble and test the next Block Pages candidate after the managed guest build."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
from time import monotonic, sleep
from urllib.parse import unquote
import zlib


BLOCK_MODULE = Path("🔌️plugin-modules/🧱️block")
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
    cores = transpile["optimized"]
    names = [entry["core"] for entry in cores]
    if "semio_hub_block_component.core.wasm" not in names or len(set(names)) != len(names):
        raise ValueError("Candidate Block transpile receipt has missing or duplicate cores")
    for entry in cores:
        name = entry["core"]
        if not re.fullmatch(r"semio_hub_block_component\.core[0-9]*\.wasm", name):
            raise ValueError(f"Invalid Block core path {name}")
        member, = entry["observation"]["files"]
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
    return {"wasmSha256": expected["wasmSha256"], "sourceTreeDigest": expected["sourceTreeDigest"], "cores": len(cores)}


def wait_for_build(run: Path, timeout: int) -> None:
    """⏳ Wait for the exact repo build to finish before staging a site."""
    deadline = monotonic() + timeout
    while monotonic() < deadline:
        status = json.loads(run.read_bytes())
        if status["state"] == "finished":
            log = run.with_name("output.log")
            diagnostics = log.read_text(errors="replace")
            terminal_errors = ("error: could not compile", "error: build failed", "failed to build component")
            if status["exitCode"] != 0 or any(error in diagnostics for error in terminal_errors):
                raise RuntimeError(f"Managed build failed. See {log}")
            return
        if status["state"] != "running":
            raise RuntimeError(f"Unexpected managed build state in {run}")
        sleep(15)
    raise TimeoutError(f"Managed build is still running. See {run.with_name('output.log')}")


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
    parser.add_argument("--puzzle-candidate", type=Path, help="Include the mounted Puzzle 5D consumer in the catalog ZIP check.")
    parser.add_argument("--puzzle3d-candidate", type=Path, help="Include the mounted Puzzle 3D consumer in the catalog file check.")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--guest-run")
    mode.add_argument("--verify-existing", type=Path)
    mode.add_argument("--candidate-name")
    args = parser.parse_args()
    if any(value is not None and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]*", value) for value in (args.guest_run, args.candidate_name, args.shell_run)):
        parser.error("Use a single candidate or run identifier")
    if args.previous_guest_sha and not re.fullmatch(r"[0-9a-f]{64}", args.previous_guest_sha):
        parser.error("Use a SHA-256 digest for --previous-guest-sha")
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
    }
    if args.verify_existing and (args.puzzle_candidate or args.puzzle3d_candidate or args.shell_run or args.promote_to or any(carriers.values())):
        parser.error("Browser fixture options require a browser release check")
    if args.verify_existing:
        print(json.dumps(verify_guest(args.verify_existing, expected_payload)), flush=True)
        return
    carriers = {variable: path.resolve(strict=True) if path else None for variable, path in carriers.items()}
    brep_environment = {**dict.fromkeys(carriers, ""), "SEMIO_BREP_IMPORT_GLB": "", "SEMIO_BREP_DROP": ""}
    name = args.guest_run or args.candidate_name
    ticket = Path(__file__).parent
    candidate = ticket / "🗑️generated" / ("s-" + sha256(name.encode()).hexdigest()[:10])
    if candidate.exists():
        raise FileExistsError(candidate)
    print(f"Building Pages for Block guest {expected['wasmSha256']}", flush=True)

    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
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
    receipt_path = candidate / ".semio-site.json"
    receipt_sha = sha256(receipt_path.read_bytes()).hexdigest()

    verifier = ticket / "🐍️verify-pages-candidate.py"
    checks = [
        (["roles"], {"SEMIO_BLOCK_ROLE_VARIANT": "block3d", "SEMIO_CAPTURE_ROLE_ARCHIVE": "catalog"}),
        (["linked-grip"], {"SEMIO_EXPECT_LINKED_GRIP_COLOR": "1"}),
        (["site", "inspection", "persistence", "pick", "history", "folder-tabs", "route-interrupt"], {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1"}),
        (["brep-roundtrip"], brep_environment),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_IMPORT_GLB": "1"}),
        (["brep-roundtrip"], {**brep_environment, "SEMIO_BREP_DROP": "1"}),
        (["puzzle3d-catalog"], {
            "SEMIO_EXPECT_PUZZLE3D_PORTABLE_CATALOG": "1",
            "SEMIO_PUZZLE3D_BASELINE_MESH_ONLY": "",
            "SEMIO_PUZZLE3D_CHECK_FIXTURE": "",
            "SEMIO_PUZZLE3D_PORTABLE_CONSUMER_ONLY": "",
        }),
        (["puzzle-catalog"], {"SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""}),
        (["puzzle-catalog-zip"], {"SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""}),
        (["interaction-performance", "startup-layout"], {"SEMIO_STARTUP_ROUTE": "block3d"}),
        (["startup-layout"], {"SEMIO_STARTUP_ROUTE": "block5d"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_REFUSE_WORLD_MESH": "1"}),
        (["world-delayed-mesh"], {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_CANCEL_WORLD_MESH": "1"}),
        (["world-mesh-progress"], {"SEMIO_STARTUP_ROUTE": "block3d"}),
        (["world-mesh-progress"], {"SEMIO_STARTUP_ROUTE": "block5d"}),
        *((["mesh"], {"SEMIO_MESH_PICK_FORMAT": name}) for name in ("stl", "glb", "gltf", "ply", "obj")),
    ]
    for variable, carrier in carriers.items():
        if carrier:
            checks.append((["brep-roundtrip"], {**brep_environment, variable: str(carrier)}))
    failed = []
    for scenarios, options in checks:
        command = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(verifier), str(candidate), "--channel", "chrome"]
        for scenario in scenarios:
            command.extend(("--scenario", scenario))
        if args.puzzle_candidate and "puzzle-catalog-zip" in scenarios:
            command.extend(("--puzzle-candidate", str(args.puzzle_candidate)))
        if args.puzzle3d_candidate and "puzzle3d-catalog" in scenarios:
            command.extend(("--puzzle3d-candidate", str(args.puzzle3d_candidate)))
        status = subprocess.run(command, env={**environment, "SEMIO_REPO_SEAL": "sealed", **options}).returncode
        if status != 0:
            failed.append((scenarios, options, status))
    verify_guest(candidate, expected_payload)
    print(json.dumps({"candidate": str(candidate), "guest": linked_guest, "puzzleCandidate": str(args.puzzle_candidate) if args.puzzle_candidate else None, "puzzle3dCandidate": str(args.puzzle3d_candidate) if args.puzzle3d_candidate else None, "failed": failed}), flush=True)
    if failed:
        raise SystemExit(1)
    if sha256(receipt_path.read_bytes()).hexdigest() != receipt_sha:
        raise RuntimeError("The Pages receipt changed between browser checks")
    if args.promote_to:
        subprocess.run([
            "repo", SITE_SCRIPT, "promote", "--candidate", str(candidate),
            "--receipt-sha256", receipt_sha, "--destination", str(args.promote_to),
        ], env=environment, check=True)
        if sha256((args.promote_to / ".semio-site.json").read_bytes()).hexdigest() != receipt_sha:
            raise RuntimeError("The installed Pages receipt differs from the verified candidate")


if __name__ == "__main__":
    main()
