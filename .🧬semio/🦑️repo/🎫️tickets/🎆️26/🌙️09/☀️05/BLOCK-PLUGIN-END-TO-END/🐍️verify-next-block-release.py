"""🧪️ Assemble and test the next Block Pages candidate after the managed guest build."""

import argparse
import json
import os
from pathlib import Path
import subprocess
from time import monotonic, sleep


def wait_for_guest(run: Path, timeout: int) -> None:
    """⏳ Wait for the exact repo build to finish before staging a site."""
    deadline = monotonic() + timeout
    while monotonic() < deadline:
        status = json.loads(run.read_bytes())
        if status["state"] == "finished":
            if status["exitCode"] != 0:
                raise RuntimeError(f"Guest build failed. See {run.with_name('output.log')}")
            return
        if status["state"] != "running":
            raise RuntimeError(f"Unexpected guest run state in {run}")
        sleep(15)
    raise TimeoutError(f"Guest build is still running. See {run.with_name('output.log')}")


def main() -> None:
    """📦️ Publish a staged candidate and exercise the real Archive and World routes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("guest_receipt")
    args = parser.parse_args()
    guest_run = Path(".cache/f/runs") / args.guest_receipt / "run.json"
    ticket = Path(__file__).parent
    candidate = ticket / "🗑️generated" / "site-next"
    if candidate.exists():
        raise FileExistsError(candidate)
    print(f"Waiting for Block guest build {args.guest_receipt}", flush=True)
    wait_for_guest(guest_run, timeout=7200)

    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    subprocess.run(["repo", "./📜️script.ts", "dev", "browser-build", "block2d", "release"], env=environment, check=True)
    subprocess.run([
        "repo", "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts",
        "publish", "--build", ".cache/b/p/m/vite/release/a4b773f6957ff738/out",
        "--contribution", "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json",
        "--variants", "block2d,block3d,block5d", "--destination", str(candidate),
    ], env=environment, check=True)

    verifier = ticket / "🐍️verify-pages-candidate.py"
    checks = [
        (["roles"], {"SEMIO_BLOCK_ROLE_VARIANT": "block3d", "SEMIO_CAPTURE_ROLE_ARCHIVE": "catalog"}),
        (["linked-grip"], {"SEMIO_EXPECT_LINKED_GRIP_COLOR": "1"}),
        (["site", "inspection", "persistence", "pick", "history", "folder-tabs"], {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1"}),
        *((["mesh"], {"SEMIO_MESH_PICK_FORMAT": name}) for name in ("stl", "glb", "gltf", "ply", "obj")),
    ]
    failed = []
    for scenarios, options in checks:
        command = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(verifier), str(candidate), "--channel", "chrome"]
        for scenario in scenarios:
            command.extend(("--scenario", scenario))
        status = subprocess.run(command, env={**environment, "SEMIO_REPO_SEAL": "sealed", **options}).returncode
        if status != 0:
            failed.append((scenarios, options, status))
    print(json.dumps({"candidate": str(candidate), "guestReceipt": args.guest_receipt, "failed": failed}), flush=True)
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
