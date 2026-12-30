"""🧪 Exercise high-risk mounted Block routes while the Puzzle consumers build."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess


def main():
    """🎛 Check an exact staged site without changing the Pages destination."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage-run", required=True)
    args = parser.parse_args()
    ticket = Path(__file__).parent
    verify = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))
    consumers = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))
    receipt = consumers["run_receipt"](args.stage_run)
    print(f"Waiting on the staged Block run {args.stage_run}", flush=True)
    verify["wait_for_builds"]([receipt], 14400)
    stage, = (json.loads(row) for row in receipt.with_name("output.log").read_text().splitlines() if row.startswith('{"site": '))
    candidate = Path(stage["site"]).resolve(strict=True)
    if not candidate.is_relative_to((ticket / "🗑️generated").resolve()):
        raise ValueError(f"Unexpected staged site {candidate}")
    if sha256((candidate / ".semio-site.json").read_bytes()).hexdigest() != stage["siteReceipt"]:
        raise ValueError("The staged Pages receipt differs from the managed Block stage")
    module = candidate / verify["BLOCK_MODULE"] / "🧾️receipt.json"
    if verify["read_guest_receipt"](module.read_bytes())["wasmSha256"] != stage["guestWasm"]:
        raise ValueError("The staged Block component receipt changed")
    runner = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "🐍️verify-pages-candidate.py"), str(candidate)]
    checks = [
        ("persistence", {"SEMIO_EXPECT_NO_UNDECLARED_CAMERA": "1", "SEMIO_PERSISTENCE_EDIT_OFFLINE": "1"}),
        ("retained-brep", {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1", "SEMIO_LARGE_BREP_SOURCE": "1", "SEMIO_BREP_FIXTURE_ONLY": "0"}),
        ("brep-5d-picker", {"SEMIO_BLOCK5D_BREP_PICKER": "1"}),
        ("mesh", {"SEMIO_MESH_PICK_VARIANT": "cancel-read", "SEMIO_MESH_PICK_FORMAT": "obj"}),
        ("mesh", {"SEMIO_MESH_PICK_VARIANT": "gltf-files", "SEMIO_MESH_PICK_FORMAT": "gltf"}),
        ("mesh", {"SEMIO_MESH_PICK_VARIANT": "gltf-textured-drop", "SEMIO_MESH_PICK_FORMAT": "gltf"}),
        ("mesh", {"SEMIO_MESH_PICK_VARIANT": "ply-rgb", "SEMIO_MESH_PICK_FORMAT": "ply"}),
        ("block-german-import-cancel", {}),
    ]
    failed = []
    for scenario, options in checks:
        print(f"Early Block check {scenario} {options.get('SEMIO_MESH_PICK_VARIANT', '')}", flush=True)
        status = subprocess.run([*runner, "--channel", "chrome", "--scenario", scenario], env={**os.environ, "SEMIO_REPO_SEAL": "sealed", **options}).returncode
        if status:
            failed.append({"scenario": scenario, "variant": options.get("SEMIO_MESH_PICK_VARIANT", "")})
    print(json.dumps({"site": str(candidate), "guestWasm": stage["guestWasm"], "failed": failed}), flush=True)
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
