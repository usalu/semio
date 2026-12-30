from pathlib import Path
import argparse
import json
import subprocess

parser = argparse.ArgumentParser(description="Check the Hub workspace manifests before compiling the native browser descriptor.")
parser.add_argument("source", type=Path)
args = parser.parse_args()
source = args.source.resolve(strict=True)
manifest = source / "🌎️hub" / "Cargo.toml"
run = subprocess.run(
    ["repo", "tools", "exec", "--light", "cargo", "--", "metadata", "--no-deps",
     "--format-version", "1", "--offline", "--locked", "--manifest-path", str(manifest)],
    stdout=subprocess.PIPE,
    stderr=subprocess.STDOUT,
    text=True,
)
if run.returncode:
    parser.exit(run.returncode, run.stdout)
report = next((json.loads(line) for line in run.stdout.splitlines() if line.startswith('{"packages":')), None)
if report is None or Path(report["workspace_root"]) != manifest.parent:
    parser.exit(1, "Cargo did not report the requested Hub workspace.\n")
members = report["workspace_members"]
if not members:
    parser.exit(1, "Cargo reported no Hub workspace members.\n")
print(f"Verified the Hub manifests and inherited dependencies for {len(members)} workspace members in {source}")
