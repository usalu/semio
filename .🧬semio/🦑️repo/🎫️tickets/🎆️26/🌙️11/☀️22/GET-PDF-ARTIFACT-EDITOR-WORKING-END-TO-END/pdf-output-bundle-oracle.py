"""📦️ Check original files and actual ZIP entry order with Python's independent reader."""
import json
from pathlib import Path
import sys
import zipfile


def main():
    directory = Path(__file__).parent
    output = Path(sys.argv[1])
    rows = json.loads((directory / "pdf-output-bundle-fixtures.json").read_text(encoding="utf-8"))
    before = len(sys.argv) > 2 and sys.argv[2] == "--before"
    for index, row in enumerate(rows):
        prefix = output / f"pdf-output-bundle-check-{index}"
        name = prefix.with_suffix(".name").read_text(encoding="utf-8")
        expected = row["output"]
        if not expected:
            assert name == "", row["name"]
        elif len(expected) == 1 and not (before and index == 0):
            assert name == expected[0][0], row["name"]
            assert prefix.with_suffix(".data").read_bytes() == expected[0][1].encode(), row["name"]
        else:
            assert name == "result.zip", row["name"]
            with zipfile.ZipFile(prefix.with_suffix(".data")) as archive:
                assert archive.testzip() is None
                assert [[name, archive.read(name).decode()] for name in archive.namelist()] == expected, row["name"]
    print(f"Python checked {len(rows)} exact owner and ZIP ordering cases.")


if __name__ == "__main__":
    main()
