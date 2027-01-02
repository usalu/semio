"""🏗️ Build the current Block browser guest after the in-flight dependency releases."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory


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
    workspace = Path.cwd()
    protocol = verify["verify_signed_protocol"](workspace)
    prerequisites = [Path(".cache/f/runs") / run / "run.json" for run in args.after]
    print(f"Waiting for in-flight release prerequisites {args.after}", flush=True)
    verify["wait_for_builds"](prerequisites, 10800)
    verify["verify_signed_protocol"](workspace, protocol)
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_STATIC_SITE": "1", "SEMIO_BUILD_MODE": "release"}
    environment.pop("SEMIO_REPO_SEAL", None)
    root_command = ["repo", "./📜️script.ts"]
    if not args.existing_guest:
        subprocess.run([*root_command, "components", "describe", "block", "--profile", "release", "--facet", "browser"], env=environment, check=True)
    receipt = Path(".cache/b/p/m/browser/release/modules/🧱️block/🧾️receipt.json")
    content = receipt.read_bytes()
    guest = verify["read_guest_receipt"](content)
    generated = ticket / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="block-", dir=generated) as folder:
        candidate = Path(folder) / "site"
        verify["verify_signed_protocol"](workspace, protocol)
        verify["stage_block_browser"](content, candidate, environment)
        if receipt.read_bytes() != content:
            raise RuntimeError("The current Block guest changed during browser staging")
        verify["verify_guest"](candidate, content)
        if args.smoke:
            verify["verify_exchange_descriptor"](candidate, require_raw_picker=True)
            verify["verify_guest_source_cut"](
                candidate / verify["BLOCK_MODULE"] / "🧾️sources.json",
                guest["sourceTreeDigest"], workspace, verify["BLOCK_RELEASE_INPUTS"],
            )
        verify["verify_signed_protocol"](workspace, protocol)
        site_receipt_bytes = (candidate / ".semio-site.json").read_bytes()
        site_receipt = sha256(site_receipt_bytes).hexdigest()
        if args.smoke:
            checker = ticket / "🐍️verify-pages-candidate.py"
            checks = (
                ("brep-roundtrip", {
                    "SEMIO_BREP_RAW_OFFLINE": "1", "SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW": "1",
                    "SEMIO_BREP_IMPORT_GLB": "", "SEMIO_BREP_DROP": "",
                }),
                ("retained-brep", {"SEMIO_EXPECT_RETAINED_BREP_EXPORT": "1"}),
                ("world-delayed-mesh", {"SEMIO_EXPECT_WORLD_MESH_LOADING": "1", "SEMIO_REFUSE_WORLD_MESH": "1"}),
                ("persistence", {}),
            )
            failed = []
            for scenario, options in checks:
                if subprocess.run(
                    ["repo", "tools", "exec", "--light", "python", "--", "-B", str(checker), str(candidate), "--scenario", scenario],
                    env={**environment, **options}, check=False,
                ).returncode:
                    failed.append(scenario)
            if failed:
                raise RuntimeError(f"Candidate smoke refused {', '.join(failed)}")
        if (candidate / ".semio-site.json").read_bytes() != site_receipt_bytes:
            raise RuntimeError("The Block Pages receipt changed during smoke verification")
        verify["verify_signed_protocol"](workspace, protocol)
        stage_id = Path(folder).name.removeprefix("block-")
        destination = generated / f"b-{stage_id}-{site_receipt[:6]}"
        if destination.exists() or destination.is_symlink():
            raise FileExistsError(destination)
        candidate.rename(destination)
    print(json.dumps({"site": str(destination), "guestWasm": guest["wasmSha256"], "siteReceipt": site_receipt}), flush=True)


if __name__ == "__main__":
    main()
