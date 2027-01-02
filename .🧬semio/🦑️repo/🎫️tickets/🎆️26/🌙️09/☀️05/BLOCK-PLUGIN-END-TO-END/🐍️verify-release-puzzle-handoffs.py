"""🧩 Verify Puzzle consumers against one receipt-pinned Block candidate."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory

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


def release_result(identifier, first_field, fields):
    """🔏️ Read exactly one producer receipt from its managed plain or archived output."""
    run = run_receipt(identifier).parent
    candidates = []
    with release_verifier["open_managed_log"](run / "output.log") as lines:
        for line in lines:
            if not line.startswith(f'{{"{first_field}":'):
                continue
            row = json.loads(line)
            if set(row) == fields:
                candidates.append(row)
    if len(candidates) != 1:
        raise ValueError(f"Expected one {first_field} receipt in {identifier}, found {len(candidates)}")
    return candidates[0]


def staged_block_candidate(identifier):
    """📦️ Locate the candidate emitted by the exact completed Block producer."""
    row = release_result(identifier, "site", {"site", "guestWasm", "siteReceipt"})
    site = Path(row["site"]).resolve(strict=True)
    if site.parent != (ticket / "🗑️generated").resolve(strict=True) or not site.name.startswith("b-"):
        raise ValueError("Block run emitted a candidate outside its ticket staging directory")
    published = site / ".semio-site.json"
    if sha256(published.read_bytes()).hexdigest() != row["siteReceipt"]:
        raise ValueError("Block candidate does not match the site receipt emitted by its producer")
    return site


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


CARRIERS = (
    ("--brep-through-hole-carrier", "pinned-Window", "2c7519b2976d0cb13fe180b9baaaaf2cb8fe5d211d2b78cb1f17c80ea129bd95"),
    ("--brep-periodic-carrier", "pinned-Cylinder", "12d60c3984b49242709d15a861c93a1e1172f939557f32775ba96efd2805ef1c"),
    ("--brep-sphere-carrier", "pinned-Sphere", "e91c2adf02c28039e4c88d96dd023e0c9eb48f285db45db7fd85d4bbc745579a"),
    ("--brep-open-face-carrier", "pinned-open-face", "cf1b6892aad43b4f793f42633b79ff479c1876c39ff40e5e140e47574f1b813c"),
)


def promote_after_handoff(block_run, handoff_run, destination, environment, expected=None):
    """🌐️ Install only after the actual mounted handoff and full release gate have passed."""
    workspace = Path.cwd()
    protocol = release_verifier["verify_signed_protocol"](workspace)
    receipt_path = destination / ".semio-site.json"
    baseline = receipt_path.read_bytes()
    if expected is not None and sha256(baseline).hexdigest() != expected:
        raise RuntimeError("The Pages folder received a different publication before the handoff watch")
    print(f"Waiting for mounted handoff {handoff_run} before full Pages verification", flush=True)
    release_verifier["wait_for_builds"]([run_receipt(block_run), run_receipt(handoff_run)], 21600)
    release_verifier["verify_signed_protocol"](workspace, protocol)
    handoff = release_result(handoff_run, "block", {"block", "blockReceiptSha256", "puzzleReleaseWasm", "puzzleConsumers"})
    candidate = staged_block_candidate(block_run)
    if Path(handoff["block"]).resolve(strict=True) != candidate or sha256((candidate / ".semio-site.json").read_bytes()).hexdigest() != handoff["blockReceiptSha256"]:
        raise ValueError("The mounted handoff belongs to a different Block Pages candidate")
    if receipt_path.read_bytes() != baseline:
        raise RuntimeError("The Pages folder received a different publication while waiting for the handoff")
    puzzle_release = (products / "browser/release/modules/🧩️puzzle/🧾️receipt.json").read_bytes()
    if json.loads(puzzle_release)["wasmSha256"] != handoff["puzzleReleaseWasm"]:
        raise RuntimeError("The Puzzle guest changed after the mounted handoff")
    claims = handoff["puzzleConsumers"]
    if set(claims) != {"puzzle2d", "puzzle3d", "puzzle5d"}:
        raise ValueError("The handoff does not attest all Puzzle consumers")
    consumers = {variant: Path(claim["path"]) for variant, claim in claims.items()}
    digests = release_verifier["verify_puzzle_receipts"](consumers, puzzle_release, source_workspace=workspace)
    if any(digests[variant] != claim["digest"] for variant, claim in claims.items()):
        raise ValueError("A Puzzle browser artifact changed after the mounted handoff")
    block_receipt = release_verifier["BLOCK_MODULE"] / "🧾️receipt.json"
    command = [sys.executable, "-B", str(ticket / "🐍️verify-next-block-release.py"),
               "--component-receipt", str(candidate / block_receipt),
               "--staged", str(candidate), "--promote-to", str(destination),
               "--expected-destination-receipt", sha256(baseline).hexdigest(),
               "--puzzle-browser-digests", json.dumps(digests),
               "--puzzle2d-candidate", str(consumers["puzzle2d"]), "--puzzle3d-candidate", str(consumers["puzzle3d"]), "--puzzle-candidate", str(consumers["puzzle5d"])]
    for option, name, digest in CARRIERS:
        path = ticket / "🗑️generated" / (name + ".sbrep")
        if sha256(path.read_bytes()).hexdigest() != digest:
            raise ValueError(f"The pinned release carrier changed: {name}")
        command.extend((option, str(path)))
    release_verifier["verify_signed_protocol"](workspace, protocol)
    subprocess.run(command, env=environment, check=True)


def main():
    """🎬 Run exact mounted BRep/mesh catalog handoffs into Puzzle."""
    parser = argparse.ArgumentParser(description=__doc__)
    puzzle_pick = parser.add_mutually_exclusive_group(required=True)
    puzzle_pick.add_argument("--puzzle-run")
    puzzle_pick.add_argument("--build-puzzle-after-block", action="store_true")
    puzzle_pick.add_argument("--promote-after-handoff-run")
    parser.add_argument("--block-run", required=True)
    block_pick = parser.add_mutually_exclusive_group()
    block_pick.add_argument("--verification-run")
    block_pick.add_argument("--block-site", type=Path)
    block_pick.add_argument("--block-candidate-from-run", action="store_true")
    parser.add_argument("--puzzle-run-includes-consumers", action="store_true")
    parser.add_argument("--promote-to", type=Path)
    parser.add_argument("--expected-destination-receipt", help="Pin the currently installed Pages receipt SHA-256.")
    args = parser.parse_args()
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    if args.expected_destination_receipt is not None:
        digest = args.expected_destination_receipt
        if not args.promote_after_handoff_run or len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            parser.error("--expected-destination-receipt requires a promotion watch and SHA-256 digest")
    if args.promote_after_handoff_run:
        if not args.promote_to or args.block_site or args.verification_run:
            parser.error("--promote-after-handoff-run requires --promote-to and the exact Block producer")
        promote_after_handoff(args.block_run, args.promote_after_handoff_run, args.promote_to.resolve(strict=True), environment, args.expected_destination_receipt)
        return
    if args.promote_to or not (args.block_site or args.verification_run or args.block_candidate_from_run):
        parser.error("Choose a Block candidate, or provide --promote-after-handoff-run with --promote-to")
    workspace = Path.cwd()
    protocol = release_verifier["verify_signed_protocol"](workspace) if args.build_puzzle_after_block else None
    block_verification_run = args.verification_run or args.block_run
    prerequisite_runs = [run_receipt(block_verification_run)]
    if args.puzzle_run:
        prerequisite_runs.append(run_receipt(args.puzzle_run))
    print(f"Waiting for release prerequisites {[path.parent.name for path in prerequisite_runs]}", flush=True)
    release_verifier["wait_for_builds"](prerequisite_runs, 10800)
    if args.block_site:
        block = args.block_site.resolve(strict=True)
    elif args.block_candidate_from_run:
        block = staged_block_candidate(args.block_run)
    else:
        block = ticket / "🗑️generated" / ("s-" + sha256(args.block_run.encode()).hexdigest()[:10])
    release_verifier["verify_exchange_descriptor"](block, require_raw_picker=args.build_puzzle_after_block)
    generations = None
    variants = ("puzzle2d", "puzzle3d", "puzzle5d")
    if args.build_puzzle_after_block:
        release_verifier["verify_signed_protocol"](workspace, protocol)
        print("Block candidate passed its release prerequisite; starting the funded Puzzle consumers", flush=True)
        command = ["repo", "capacity", "run", "--memory=1792", "--cpu=1", "--",
                   "repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "🐍️build-puzzle-consumers.py")]
        with TemporaryDirectory(prefix="p-", dir=ticket / "🗑️generated") as folder:
            log = Path(folder) / "producer.log"
            with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace") as process, log.open("w", encoding="utf-8") as output:
                for line in process.stdout:
                    print(line, end="", flush=True)
                    if line.startswith('{"browserArtifact":'):
                        output.write(line)
                if process.wait():
                    raise subprocess.CalledProcessError(process.returncode, command)
            generations = release_verifier["read_browser_builds"](log, requested=variants)
    elif args.puzzle_run_includes_consumers:
        if not args.puzzle_run:
            parser.error("--puzzle-run-includes-consumers requires --puzzle-run")
        generations = release_verifier["read_browser_builds"](run_receipt(args.puzzle_run).with_name("output.log"), requested=variants)
    expected = (products / "browser/release/modules/🧩️puzzle/🧾️receipt.json").read_bytes()
    receipt = json.loads(expected)
    if (receipt.get("pluginId"), receipt.get("packageId"), receipt.get("profile"), receipt.get("target")) != ("puzzle", "semio:puzzle", "release", "wasm32-wasip2"):
        raise ValueError("Unexpected Puzzle release receipt")
    pairs = [("puzzle2d", "block2d-puzzle2d", "--puzzle2d-candidate"), ("puzzle3d", "puzzle3d-catalog", "--puzzle3d-candidate"), ("puzzle5d", "puzzle-catalog-zip", "--puzzle-candidate")]
    need_consumers = not (args.puzzle_run_includes_consumers or args.build_puzzle_after_block)
    consumers = ({variant: Path(generation["path"]) for variant, generation in generations.items()} if generations else
                 {variant: consumer(variant, expected, environment, build=need_consumers) for variant, _, _ in pairs})
    source_workspace = workspace if args.build_puzzle_after_block else None
    digests = release_verifier["verify_puzzle_receipts"](consumers, expected, generations, source_workspace=source_workspace)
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
    if release_verifier["verify_puzzle_receipts"](consumers, expected, generations, source_workspace=source_workspace) != digests:
        raise RuntimeError("A Puzzle browser artifact changed during mounted verification")
    if protocol is not None:
        release_verifier["verify_signed_protocol"](workspace, protocol)
    claims = {variant: {"path": str(path.resolve(strict=True)), "digest": digests[variant]} for variant, path in consumers.items()}
    print(json.dumps({"block": str(block), "blockReceiptSha256": digest, "puzzleReleaseWasm": receipt["wasmSha256"], "puzzleConsumers": claims}), flush=True)


if __name__ == "__main__":
    main()
