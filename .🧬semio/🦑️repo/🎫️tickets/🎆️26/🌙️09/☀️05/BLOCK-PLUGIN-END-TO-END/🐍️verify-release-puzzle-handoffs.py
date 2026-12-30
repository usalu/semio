"""🧩 Verify both Puzzle consumers against one receipt-pinned Block candidate."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

ticket = Path(__file__).parent
release_verifier = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))
runs = Path(".cache/f/runs")
products = Path(".cache/b/p/m")
puzzle_module = Path("🔌️plugin-modules/🧩️puzzle/🧾️receipt.json")


def run_receipt(identifier):
    """🧾 Resolve a single managed run."""
    if Path(identifier).name != identifier or not identifier.startswith("20") or not identifier.replace("-", "").isalnum():
        raise ValueError(f"Invalid managed run identifier: {identifier}")
    return runs / identifier / "run.json"


def consumer(variant, expected, environment, *, build):
    """🏗️ Build the consumer and locate its exact linked guest."""
    if build:
        subprocess.run(["repo", "./📜️script.ts", "dev", "browser-build", variant, "release"], env=environment, check=True)
    matches = []
    for path in (products / "vite/release").glob("*/out/.semio-artifact.json"):
        if json.loads(path.read_bytes()).get("owner") != f"os-dev:{variant}:react":
            continue
        receipt = path.parent / puzzle_module
        if receipt.is_file() and receipt.read_bytes() == expected:
            matches.append(path)
    if not matches:
        raise FileNotFoundError(f"No {variant} build linked the verified Puzzle guest")
    return max(matches, key=lambda match: match.stat().st_mtime_ns).parent


def main():
    """🎬 Run exact mounted BRep/mesh catalog handoffs into Puzzle."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--puzzle-run", required=True)
    parser.add_argument("--block-run", required=True)
    block_pick = parser.add_mutually_exclusive_group(required=True)
    block_pick.add_argument("--verification-run")
    block_pick.add_argument("--block-site", type=Path)
    parser.add_argument("--puzzle-run-includes-consumers", action="store_true")
    args = parser.parse_args()
    block_verification_run = args.verification_run or args.block_run
    print(f"Waiting for Puzzle {args.puzzle_run} and Block {block_verification_run}", flush=True)
    release_verifier["wait_for_builds"]([run_receipt(args.puzzle_run), run_receipt(block_verification_run)], 7200)
    expected = (products / "browser/release/modules/🧩️puzzle/🧾️receipt.json").read_bytes()
    receipt = json.loads(expected)
    if (receipt.get("pluginId"), receipt.get("packageId"), receipt.get("profile"), receipt.get("target")) != ("puzzle", "semio:puzzle", "release", "wasm32-wasip2"):
        raise ValueError("Unexpected Puzzle release receipt")
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    pairs = [("puzzle3d", "puzzle3d-catalog", "--puzzle3d-candidate"), ("puzzle5d", "puzzle-catalog-zip", "--puzzle-candidate")]
    consumers = {variant: consumer(variant, expected, environment, build=not args.puzzle_run_includes_consumers) for variant, _, _ in pairs}
    if args.block_site:
        block = args.block_site.resolve(strict=True)
    else:
        block = ticket / "🗑️generated" / ("s-" + sha256(args.block_run.encode()).hexdigest()[:10])
    release_verifier["verify_exchange_descriptor"](block)
    installed = block / ".semio-site.json"
    digest = sha256(installed.read_bytes()).hexdigest()
    for variant, scenario, option in pairs:
        subprocess.run(
            [sys.executable, "-B", str(ticket / "🐍️verify-pages-candidate.py"), str(block),
             "--channel", "chrome", "--scenario", scenario, option, str(consumers[variant])],
            env={**environment, "SEMIO_REPO_SEAL": "sealed", "SEMIO_EXPECT_PUZZLE3D_PORTABLE_CATALOG": "1",
                 "SEMIO_PUZZLE3D_BASELINE_MESH_ONLY": "", "SEMIO_PUZZLE3D_CHECK_FIXTURE": "",
                 "SEMIO_PUZZLE3D_PORTABLE_CONSUMER_ONLY": "", "SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE": ""},
            check=True,
        )
        if sha256(installed.read_bytes()).hexdigest() != digest:
            raise RuntimeError("The Block Pages receipt changed between Puzzle consumer checks")
        if (consumers[variant] / puzzle_module).read_bytes() != expected:
            raise RuntimeError(f"The linked {variant} guest changed during browser verification")
    subprocess.run(
        [sys.executable, "-B", str(ticket / "🐍️verify-pages-candidate.py"), str(block),
         "--channel", "chrome", "--scenario", "stored-mesh-catalog", "--scenario", "folder-tabs",
         "--puzzle3d-candidate", str(consumers["puzzle3d"]), "--puzzle-candidate", str(consumers["puzzle5d"])],
        env={**environment, "SEMIO_REPO_SEAL": "sealed"}, check=True,
    )
    if sha256(installed.read_bytes()).hexdigest() != digest or any(
        (path / puzzle_module).read_bytes() != expected for path in consumers.values()
    ):
        raise RuntimeError("The Block or Puzzle receipt changed during the retained mesh round trip")
    print(json.dumps({"block": str(block), "blockReceiptSha256": digest, "puzzleReleaseWasm": receipt["wasmSha256"]}), flush=True)


if __name__ == "__main__":
    main()
