import argparse
import os
from pathlib import Path
import subprocess


def run_update(root, environment, manifest, *, locked, offline):
    command = ["repo", "tools", "exec"]
    if locked:
        command.append("--light")
    command.extend(["cargo", "--", "update", "--workspace"])
    if locked:
        command.append("--locked")
    if offline:
        command.append("--offline")
    command.extend(["--manifest-path", str(manifest)])
    return subprocess.run(command, cwd=root, env=environment, text=True, capture_output=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--match", default="")
    args = parser.parse_args()
    root = args.snapshot.resolve(strict=True)
    live = Path.cwd().resolve()
    if root == live or root.is_relative_to(live) or not (root / "🏢️semio-tech/🎡️play/📋️project.json").is_file():
        parser.error("Expected a separate Play source snapshot")
    environment = {
        **os.environ,
        "SEMIO_WORKSPACE_ROOT": str(root),
        "REPO_ROOT": str(root),
        "SEMIO_MACHINE_STATE_DIRECTORY": str(live / ".cache"),
        "SEMIO_SOURCE_SNAPSHOT_MODE": "off",
        "SEMIO_LANGUAGE": "en",
    }
    locks = sorted(root.glob("✏️s/🔌️plugins/*/🧩️extensions/*/Cargo.lock")) + [root / "🌎️hub/Cargo.lock"]
    failures = 0
    for lock in locks:
        relative = lock.relative_to(root)
        if args.match not in str(relative):
            continue
        manifest = lock.with_name("Cargo.toml")
        if not lock.is_file() or not manifest.is_file() or lock.is_symlink() or lock.resolve() != lock or manifest.resolve() != manifest:
            raise ValueError(f"Unverified snapshot inputs: {relative}")
        probe = run_update(root, environment, manifest, locked=True, offline=True)
        if probe.returncode == 0:
            print(f"current {relative}", flush=True)
            continue
        details = probe.stderr + probe.stdout
        expected = any(message in details for message in (
            "needs to be updated", "attempting to make an HTTP request", "no matching package named",
            "failed to download", "lock file needs to be updated", "cannot update the lock file",
        ))
        if not args.apply or not expected:
            print(f"{'stale or offline' if expected else 'probe failed'} {relative}", flush=True)
            print(details[-700:], flush=True)
            failures += not expected
            continue
        result = run_update(root, environment, manifest, locked=False, offline=True)
        if result.returncode:
            result = run_update(root, environment, manifest, locked=False, offline=False)
        if result.returncode:
            print(f"refresh failed {relative}\n{(result.stderr + result.stdout)[-1400:]}", flush=True)
            failures += 1
        else:
            print(f"refreshed {relative}", flush=True)
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
