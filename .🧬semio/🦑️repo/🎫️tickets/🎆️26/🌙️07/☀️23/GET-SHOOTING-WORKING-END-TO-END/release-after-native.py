"""🎬️ Wait for the owned native Shooting release, verify its exact package, and install it locally."""

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import subprocess
import runpy
import time

PYTHON = ["repo", "tools", "exec", "--light", "python", "--", "-B"]
CAPACITY = ["repo", "--language=en", "capacity", "run"]
BROWSER = [*CAPACITY, "--memory=1150", "--cpu=3", "--"]
REPO_DATA = next(parent for parent in Path(__file__).resolve().parents if parent.name == "🦑️repo")
PLAYWRIGHT_CACHE = REPO_DATA / "⚡️cache/tools/ms-playwright"
SITE_PATCH_TOOL = Path(__file__).with_name("site-source-patch.py").resolve()
PUBLISH = ["repo", "tools", "exec", "--light", "bun", "--"]
PROTECTED = {
    "CNAME": "b4bbc5c9734978966fce6b170e39a1e81abfcb27f1dce07f2b21c29f9e16fb22",
    "README.md": "402e3c0288d1b7b7b6d39e306a0f01bdfbc7cfbf2c3abb3cd7c26a4a8084112c",
}


def run(args, **kwargs):
    command = [str(value) for value in args]
    if command[:len(BROWSER)] == BROWSER and PLAYWRIGHT_CACHE.is_dir():
        environment = kwargs.get("env")
        environment = dict(os.environ if environment is None else environment)
        environment.setdefault("PLAYWRIGHT_BROWSERS_PATH", str(PLAYWRIGHT_CACHE))
        kwargs["env"] = environment
    subprocess.run(command, check=True, **kwargs)


def wait_for_run(status):
    """🕰️ Waits for the owned process to record a terminal outcome."""
    terminal = {"finished", "failed", "cancelled"}
    while True:
        record = json.loads(status.read_bytes())
        if record["state"] in terminal:
            return record
        if record["state"] != "running":
            raise RuntimeError(f"Unexpected release run state {record['state']}")
        if os.name != "nt":
            try:
                os.kill(record["pid"], 0)
            except ProcessLookupError:
                final = json.loads(status.read_bytes())
                if final["state"] in terminal:
                    continue
                raise RuntimeError("The release process disappeared before reporting an exit")
        time.sleep(20)


def wait_for_native(status):
    """✅️ Requires a completed producer before consuming its staged output."""
    record = wait_for_run(status)
    if record.get("exitCode") != 0:
        raise RuntimeError(f"Release producer ended as {record['state']} with exit code {record.get('exitCode')}")


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def read_site_snapshot(root, workspace, pins=None):
    """🧊️ Verifies the checkout snapshot roster and its exact staged site sources."""
    if root.is_symlink():
        raise ValueError("The site snapshot must be a physical checkout")
    root = root.resolve(strict=True)
    workspace = workspace.resolve(strict=True)
    marker = root / ".snapshot.json"
    inventory = root / ".snapshot.rows"
    if marker.is_symlink() or inventory.is_symlink():
        raise ValueError("The site snapshot must have a physical marker and inventory")
    metadata = json.loads(marker.read_bytes())
    digest = metadata.get("digest")
    if (metadata.get("version") != 1 or metadata.get("origin") != str(workspace)
            or not isinstance(digest, str) or len(digest) != 64 or root.name != digest[:12]
            or sha(inventory) != digest):
        raise ValueError("The site snapshot inventory does not identify this checkout")
    if pins is not None:
        remaining = dict(pins)
        with inventory.open("rb") as rows:
            for row in rows:
                kind, path, value, *_ = row.rstrip(b"\n").split(b"\t")
                if kind != b"f":
                    continue
                name = path.decode()
                if remaining.get(name) == value.decode("ascii"):
                    remaining.pop(name)
                    if not remaining:
                        break
        if remaining:
            raise ValueError(f"The site snapshot inventory does not bind {next(iter(remaining))}")
        verify_release_pins(root, pins.items())
    return {"path": str(root), "digest": digest}


def verify_release_pins(root, pins):
    """🔏️ Compares physical files within the selected source root to their pinned hashes."""
    for name, expected in pins:
        relative = PurePosixPath(name)
        if relative.is_absolute() or ".." in relative.parts or relative.as_posix() != name:
            raise ValueError(f"Unmanaged staged source: {name}")
        source = root.joinpath(*relative.parts)
        if source.resolve() != source or not source.is_file() or sha(source) != expected:
            raise ValueError(f"A release source changed: {name}")


def site_patch_binding(manifest, source_root, site_sources):
    """🪡️ Binds a reviewed source change to one pinned renderer file."""
    if source_root is None or manifest.is_symlink() or not manifest.resolve(strict=True).is_relative_to(SITE_PATCH_TOOL.parent):
        raise ValueError("A renderer patch requires a snapshot and a physical ticket manifest")
    binding, _ = runpy.run_path(str(SITE_PATCH_TOOL))["read_site_patch"](manifest, source_root)
    if not set(binding.get("targets", {binding.get("target"): None})).issubset(site_sources):
        raise ValueError("The renderer patch must update a pinned site source")
    return binding


def verify_stage_inputs(workspace, checkpoint, expected_sha, candidate, receipt_sha):
    """🔏️ Revalidates a completed stage's authored inputs before acceptance or publication."""
    root = Path(__file__).resolve().parent / "🗑️generated"
    if checkpoint.is_symlink() or not checkpoint.resolve(strict=True).is_relative_to(root.resolve(strict=True)):
        raise ValueError("The stage checkpoint must be under the ticket generated folder")
    data = checkpoint.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected_sha:
        raise ValueError("The stage checkpoint changed while waiting for release")
    record = json.loads(data)
    binding = record["binding"]
    if str(candidate) != binding["candidate"] or receipt_sha != record["receiptSha256"]:
        raise ValueError("The stage checkpoint identifies a different staged package")
    workspace = workspace.resolve(strict=True)
    snapshot = binding.get("siteSnapshot")
    if snapshot is None:
        verify_release_pins(workspace, binding["siteSources"].items())
    elif read_site_snapshot(Path(snapshot["path"]), workspace, binding["siteSources"]) != snapshot:
        raise ValueError("The site snapshot changed after staging")
    if patch := binding.get("sitePatch"):
        patched = site_patch_binding(Path(patch["path"]), Path(snapshot["path"]) if snapshot else None, binding["siteSources"])
        if patched != patch:
            raise ValueError("The renderer patch changed after staging")
    verify_release_pins(workspace, binding["nativeSources"])


def acceptance_receipt_mark(digest):
    """🔏️ Names the successful browser gate set for one staged receipt."""
    return f"Shooting browser acceptance v1 {digest}"


def roster(path):
    receipt = json.loads(path.read_bytes())
    files = {row["path"]: (row["bytes"], row["sha256"]) for row in receipt["files"]}
    if receipt["version"] != 1 or len(files) != len(receipt["files"]):
        raise ValueError(f"Invalid flat Pages receipt {path}")
    return files


def protect(site):
    for filename, expected in PROTECTED.items():
        if sha(site / filename) != expected:
            raise ValueError(f"Protected Pages file changed: {filename}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native-status", required=True, type=Path)
    parser.add_argument("--sibling", required=True, type=Path)
    parser.add_argument("--destination", required=True, type=Path)
    parser.add_argument("--prior-sha256", required=True)
    parser.add_argument("--core", required=True, type=Path)
    parser.add_argument("--publisher", required=True, type=Path)
    parser.add_argument("--source-sha256", nargs=2, action="append", default=[], metavar=("PATH", "SHA256"))
    parser.add_argument("sources", nargs="+", type=Path)
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    staging = args.sibling.resolve(strict=True) / "🗑️generated"
    site = args.destination.resolve(strict=True)
    raw, candidate = staging / "r", staging / "v"
    receipt = candidate / ".semio-site.json"
    baseline = staging / "y/.semio-site.json"
    installed = site / ".semio-site.json"
    if any(path.exists() or path.is_symlink() for path in (raw, candidate)):
        raise FileExistsError("Fresh release staging paths must be empty")
    if sha(baseline) != args.prior_sha256:
        raise ValueError("The reviewed interim receipt changed")
    old_roster = roster(baseline)
    plan_path = ticket / "🗑️generated/release-plan.log"

    frozen = Path.home() / ".rb/shooting"
    source_receipt = {Path(path): value for path, value in args.source_sha256}
    if set(source_receipt) != set(args.sources):
        raise ValueError("Every refreshed source needs exactly one pinned hash")
    if len(args.source_sha256) != len(source_receipt) or any(
        path.is_absolute() or ".." in path.parts for path in source_receipt
    ):
        raise ValueError("Pinned sources must be unique workspace-relative paths")
    for path, digest in source_receipt.items():
        if sha(path) != digest:
            raise ValueError(f"Live source differs from the accepted source: {path}")

    print("Waiting for owned native release", flush=True)
    wait_for_native(args.native_status)
    run([*PYTHON, ticket / "check-browser-release.py", ".cache/b/p/m", "--copy-icon", "clipboard",
         "--source-root", frozen])
    run(["sh", args.sibling / "site-refresh.sh", *args.sources], env=dict(os.environ, SITE_TEST=str(raw)))
    for path, digest in source_receipt.items():
        if sha(frozen / path) != digest:
            raise ValueError(f"Frozen source differs from the accepted source: {path}")
    run([*PYTHON, args.sibling / "site-publish.py", raw, candidate])
    accepted = sha(receipt)
    run([*PYTHON, ticket / "pages-check.py", candidate, "--component-core", args.core])
    run([*BROWSER, "sh", args.sibling / "site-journey.sh", candidate])
    run([*BROWSER, *PYTHON, ticket / "run-cross-browser.py", candidate, "--case", "webkit"])
    run([*BROWSER, *PYTHON, ticket / "run-firefox-bidi-drop.py", candidate])
    run([*BROWSER, *PYTHON, ticket / "run-backup-smoke.py", candidate])

    run([*PYTHON, ticket / "pages-check.py", site, "--receipt", baseline])
    protect(site)
    if roster(installed) != old_roster or sha(receipt) != accepted:
        raise ValueError("Pages ownership or accepted package changed during validation")
    command = [*PUBLISH, args.publisher, "promote", "--candidate", candidate, "--receipt-sha256",
               accepted, "--destination", site]
    with plan_path.open("x", encoding="utf-8") as plan:
        run([*command, "--dry-run"], stdout=plan)
    run([*PYTHON, ticket / "pages_plan_check.py", site, baseline, args.prior_sha256, plan_path,
         "--candidate-receipt", receipt])
    if roster(installed) != old_roster:
        raise ValueError("Pages ownership changed after the dry run")
    run(command)
    run([*PYTHON, ticket / "pages-check.py", site, "--receipt", receipt, "--component-core", args.core])
    protect(site)
    if roster(installed) != roster(receipt):
        raise ValueError("Installed ownership differs from the accepted package")
    print("Installed pinned release", accepted, flush=True)
    run([*BROWSER, "sh", args.sibling / "site-journey.sh", site, "1,18"])


if __name__ == "__main__":
    main()
