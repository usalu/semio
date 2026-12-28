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
wait_for_build = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))["wait_for_build"]
runs = Path(".cache/f/runs")
products = Path(".cache/b/p/m")
puzzle_module = Path("🔌️plugin-modules/🧩️puzzle/🧾️receipt.json")


def run_receipt(identifier):
    """🧾 Resolve a single managed run."""
    if Path(identifier).name != identifier or not identifier.startswith("20") or not identifier.replace("-", "").isalnum():
        raise ValueError(f"Invalid managed run identifier: {identifier}")
    return runs / identifier / "run.json"


def consumer(variant, expected, environment):
    """🏗️ Build the consumer and locate its exact linked guest."""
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
    parser.add_argument("--verification-run", required=True)
    args = parser.parse_args()
    print(f"Waiting for Puzzle guest {args.puzzle_run}", flush=True)
    wait_for_build(run_receipt(args.puzzle_run), 7200)
    expected = (products / "browser/release/modules/🧩️puzzle/🧾️receipt.json").read_bytes()
    receipt = json.loads(expected)
    if (receipt.get("pluginId"), receipt.get("packageId"), receipt.get("profile"), receipt.get("target")) != ("puzzle", "semio:puzzle", "release", "wasm32-wasip2"):
        raise ValueError("Unexpected Puzzle release receipt")
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    pairs = [("puzzle3d", "puzzle3d-catalog", "--puzzle3d-candidate"), ("puzzle5d", "puzzle-catalog-zip", "--puzzle-candidate")]
    consumers = {variant: consumer(variant, expected, environment) for variant, _, _ in pairs}
    print(f"Waiting for Block browser verification {args.verification_run}", flush=True)
    wait_for_build(run_receipt(args.verification_run), 7200)
    block = ticket / "🗑️generated" / ("s-" + sha256(args.block_run.encode()).hexdigest()[:10])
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
    print(json.dumps({"block": str(block), "blockReceiptSha256": digest, "puzzleReleaseWasm": receipt["wasmSha256"]}), flush=True)


if __name__ == "__main__":
    main()
