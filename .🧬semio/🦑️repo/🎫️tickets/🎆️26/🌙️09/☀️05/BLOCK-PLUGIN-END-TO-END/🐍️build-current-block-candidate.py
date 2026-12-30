"""🏗️ Build the current Block browser guest after the in-flight dependency releases."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess


def main():
    """📦 Build and test a staged candidate with the real mounted Block apps."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--after", action="append", default=[])
    parser.add_argument("--existing-guest", action="store_true")
    parser.add_argument("--smoke", action="store_true")
    args = parser.parse_args()
    ticket = Path(__file__).parent
    verify_path = ticket / "🐍️verify-next-block-release.py"
    verify = runpy.run_path(str(verify_path))
    prerequisites = [Path(".cache/f/runs") / run / "run.json" for run in args.after]
    print(f"Waiting for in-flight release prerequisites {args.after}", flush=True)
    verify["wait_for_builds"](prerequisites, 10800)
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    root_command = ["repo", "./📜️script.ts"]
    if not args.existing_guest:
        subprocess.run([*root_command, "components", "describe", "block", "--profile", "release", "--facet", "browser"], env=environment, check=True)
    receipt = Path(".cache/b/p/m/browser/release/modules/🧱️block/🧾️receipt.json")
    content = receipt.read_bytes()
    guest = verify["read_guest_receipt"](content)
    subprocess.run([*root_command, "dev", "browser-build", "block2d", "release"], env=environment, check=True)
    built = verify["BROWSER_BUILD"] / verify["BLOCK_MODULE"] / "🧾️receipt.json"
    if receipt.read_bytes() != content or built.read_bytes() != content:
        raise RuntimeError("The browser assembly did not retain the exact Block guest")
    destination = ticket / "🗑️generated" / ("b-" + sha256(content).hexdigest()[:10])
    subprocess.run(
        ["repo", verify["SITE_SCRIPT"], "publish", "--build", str(verify["BROWSER_BUILD"]),
         "--contribution", "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json",
         "--variants", "block2d,block3d,block5d", "--destination", str(destination)],
        env=environment, check=True,
    )
    verify["verify_guest"](destination, content)
    site_receipt = sha256((destination / ".semio-site.json").read_bytes()).hexdigest()
    print(json.dumps({"site": str(destination), "guestWasm": guest["wasmSha256"], "siteReceipt": site_receipt}), flush=True)
    if args.smoke:
        checker = ticket / "🐍️verify-pages-candidate.py"
        checks = (
            ("brep-roundtrip", {}),
            ("retained-brep", {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1"}),
            ("world-delayed-mesh", {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_REFUSE_WORLD_MESH": "1"}),
            ("persistence", {}),
        )
        failed = []
        for scenario, options in checks:
            if subprocess.run(
                ["repo", "tools", "exec", "--light", "python", "--", "-B", str(checker), str(destination), "--scenario", scenario],
                env={**environment, **options}, check=False,
            ).returncode:
                failed.append(scenario)
        if failed:
            raise RuntimeError(f"Candidate smoke refused {', '.join(failed)}")


if __name__ == "__main__":
    main()
