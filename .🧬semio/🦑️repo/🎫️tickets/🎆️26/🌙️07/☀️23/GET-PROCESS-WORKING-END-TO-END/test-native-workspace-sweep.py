#!/usr/bin/env python3
"""🧪 Checks the native sweep plan against a locked Cargo metadata receipt."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("metadata", type=Path)
    args = parser.parse_args()
    metadata = json.loads(args.metadata.read_text(encoding="utf-8"))
    members = set(metadata["workspace_members"])
    targets = [
        target
        for package in metadata["packages"]
        if package["id"] in members
        for target in package["targets"]
    ]
    integration = sorted(target["name"] for target in targets if "test" in target["kind"] and target["test"])
    libraries = sum("lib" in target["kind"] and target["test"] for target in targets)
    doctests = sum(target["doctest"] for target in targets)
    if not libraries or not doctests or not integration:
        raise ValueError("Cargo metadata omits a Process3D test surface")

    runner = Path(__file__).with_name("native-workspace-sweep.py")
    output = subprocess.check_output([sys.executable, str(runner), "plan"], text=True).splitlines()
    expected = ["lib:workspace --workspace --lib", "doc:workspace --workspace --doc"]
    expected.extend(f"test:{name} --workspace --test {name}" for name in integration)
    if sorted(output) != sorted(expected):
        missing = sorted(set(expected) - set(output))
        unexpected = sorted(set(output) - set(expected))
        raise ValueError(f"Sweep differs from Cargo metadata. Missing {missing}. Unexpected {unexpected}.")
    print(f"Matched {libraries} library, {doctests} doctest and {len(integration)} integration targets")


if __name__ == "__main__":
    main()
