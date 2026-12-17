"""Check the shared new-tree custody cases with pathlib and os.rename."""
import json
from pathlib import Path
import os
import sys
import tempfile

fixture = json.loads(Path(__file__).with_name("tree.json").read_bytes())
with tempfile.TemporaryDirectory(dir=sys.argv[1], prefix="artifact-oracle-") as directory:
    for case in fixture["cases"]:
        root = Path(directory) / case["name"]
        root.mkdir()
        destination = root / "overlay"

        def compete():
            destination.mkdir()
            (destination / "foreign").write_bytes(b"keep")

        if case["name"] == "competing":
            compete()
        published = False
        with tempfile.TemporaryDirectory(dir=root, prefix=".p") as staging:
            tree = Path(staging) / "tree"
            tree.mkdir()
            for name, body in fixture["files"].items():
                member = tree / name
                member.parent.mkdir(parents=True, exist_ok=True)
                member.write_bytes(body.encode())
                if case["stop"] == "during-write":
                    break
            if case["stop"] == "compete-after-write":
                compete()
            if case["stop"] != "during-write":
                try:
                    os.rename(tree, destination)
                    published = True
                except OSError:
                    if not (destination / "foreign").is_file():
                        raise
        assert published == case["published"]
        if published:
            assert {name: (destination / name).read_bytes() for name in fixture["files"]} == {
                name: body.encode() for name, body in fixture["files"].items()
            }
        elif case["foreign"]:
            assert (destination / "foreign").read_bytes() == b"keep"
        else:
            assert not destination.exists()
        assert {entry.name for entry in root.iterdir()} <= {"overlay"}
print(f'Python matched {len(fixture["cases"])} tree-publication decisions')
