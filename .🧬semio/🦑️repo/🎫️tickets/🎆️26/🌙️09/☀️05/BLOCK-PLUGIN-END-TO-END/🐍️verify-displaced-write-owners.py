"""🧪️ Verify the document replacement write owners and their separate mounted callers."""

import json
from pathlib import Path
import re
import sys


def main():
    """📚️ Match the neutral ownership fixture against the selected repository root."""
    fixture = json.loads(Path(__file__).with_name("🔣️displaced-write-owners.json").read_text())
    root = Path(sys.argv[1]) / fixture["root"]
    for row in fixture["cases"]:
        owner = (root / row["owner"]).read_text()
        caller = (root / row["call"]).read_text()
        name = row["name"]
        assert not re.search(r"\b" + fixture["obsolete"] + r"\s*\(", owner)
        assert len(re.findall(r"\bfn\s+" + name + r"\s*\(", owner)) == 1, row["purpose"]
        assert caller.count(f".{name}({row['argument']})") == 1, row["purpose"]
        assert row["behavior"] in owner, row["purpose"]
        print(row["purpose"])


if __name__ == "__main__":
    main()
