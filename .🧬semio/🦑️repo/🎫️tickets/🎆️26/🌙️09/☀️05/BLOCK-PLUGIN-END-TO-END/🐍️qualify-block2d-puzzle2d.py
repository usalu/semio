"""🧩 Qualify the mounted Block2D catalog handoff against the linked Puzzle2D release."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory


def main():
    """📦 Build the additional Puzzle shell after the primary producers have completed."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage-run", required=True)
    parser.add_argument("--puzzle-run", required=True)
    arguments = parser.parse_args()
    ticket = Path(__file__).parent
    verify = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))
    artifacts = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))
    stage = artifacts["run_receipt"](arguments.stage_run)
    puzzle = artifacts["run_receipt"](arguments.puzzle_run)
    print(f"Waiting for Puzzle release {arguments.puzzle_run}", flush=True)
    verify["wait_for_builds"]([puzzle], 14400)
    puzzle_generations = verify["read_browser_builds"](puzzle.with_name("output.log"), requested=("puzzle3d", "puzzle5d"))
    guest_path = verify["PUZZLE_MODULE"] / "🧾️receipt.json"
    guests = set()
    for generation in puzzle_generations.values():
        claim, = (row for row in generation["files"] if row["path"] == guest_path.as_posix())
        guest = (Path(generation["path"]) / guest_path).read_bytes()
        if (len(guest), sha256(guest).hexdigest()) != (claim["bytes"], claim["sha256"]):
            raise ValueError("A primary Puzzle guest differs from the attested browser product")
        guests.add(guest)
    if len(guests) != 1:
        raise ValueError("The primary Puzzle browser consumers do not share one guest")
    puzzle_guest, = guests
    print(f"Pinned the Puzzle guest. Waiting for Block stage {arguments.stage_run}", flush=True)
    verify["wait_for_builds"]([stage], 14400)
    with stage.with_name("output.log").open(encoding="utf-8", errors="replace") as output:
        staged, = (json.loads(row) for row in output if row.startswith('{"site": '))
    block = Path(staged["site"]).resolve(strict=True)
    generated = (ticket / "🗑️generated").resolve(strict=True)
    if not block.is_relative_to(generated):
        raise ValueError("Block stage is outside the ticket products")
    site = block / ".semio-site.json"
    if sha256(site.read_bytes()).hexdigest() != staged["siteReceipt"]:
        raise ValueError("Block Pages receipt changed")
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_UNIT_CACHE_REMOTE": "off",
                   "SEMIO_STATIC_SITE": "1", "SEMIO_LANGUAGE": "en", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    with TemporaryDirectory(prefix="v2-", dir=generated) as folder:
        folder = Path(folder)
        log = folder / "release.log"
        command = ["repo", "./📜️script.ts", "dev", "browser-build", "puzzle2d", "release"]
        with subprocess.Popen(command, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace", env=environment) as process, log.open("w", encoding="utf-8") as capture:
            for row in process.stdout:
                print(row, end="", flush=True)
                if row.startswith('{"browserArtifact":'):
                    capture.write(row)
            result = process.wait()
            if result:
                raise subprocess.CalledProcessError(result, command)
        generation = verify["read_browser_builds"](log, requested=("puzzle2d",))
        candidates = verify["snapshot_browser_builds"](generation, folder / "p", verify["PUZZLE_MODULE"] / "🧾️receipt.json")
        verify["verify_puzzle_receipts"](candidates, puzzle_guest, generation)
        subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "🐍️verify-pages-candidate.py"),
                        str(block), "--channel", "chrome", "--scenario", "block2d-puzzle2d",
                        "--puzzle2d-candidate", str(candidates["puzzle2d"])],
                       env={**environment, "SEMIO_REPO_SEAL": "sealed"}, check=True)
        verify["verify_puzzle_receipts"](candidates, puzzle_guest, generation)
        if sha256(site.read_bytes()).hexdigest() != staged["siteReceipt"]:
            raise ValueError("The Block Pages receipt changed during the 2D handoff")


if __name__ == "__main__":
    main()
