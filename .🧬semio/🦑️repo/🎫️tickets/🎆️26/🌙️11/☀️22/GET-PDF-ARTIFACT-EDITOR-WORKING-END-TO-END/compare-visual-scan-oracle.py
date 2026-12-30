"""🖼️ Verify incremental scan fixtures using SQLite and an independent PDF renderer."""
import json
from pathlib import Path
from runpy import run_path
import sqlite3
import sys

pdf_oracle = run_path(str(Path(__file__).with_name("compare-visual-oracle.py")))
build = pdf_oracle["build"]
inspect = pdf_oracle["inspect"]


def compare(before, after, width):
    with sqlite3.connect(":memory:") as db:
        db.execute("CREATE TABLE sample (n INTEGER, earlier BLOB, current BLOB)")
        db.executemany("INSERT INTO sample VALUES (?, ?, ?)", (
            (offset // 4, before[offset:offset+4], after[offset:offset+4])
            for offset in range(0, len(before), 4)
        ))
        count, left, top, right, bottom = db.execute(
            "SELECT count(*), min(n % ?), min(n / ?), max(n % ?) + 1, max(n / ?) + 1 "
            "FROM sample WHERE earlier <> current",
            (width,) * 4,
        ).fetchone()
    return {"bounds": [left, top, right, bottom], "changedPixels": count} if count else None


def opaque_rgba(rgb):
    return bytes(channel for offset in range(0, len(rgb), 3) for channel in (*rgb[offset:offset+3], 255))


def main():
    directory = Path(__file__).parent
    output = Path(sys.argv[1])
    output.mkdir(parents=True, exist_ok=True)
    fixtures = json.loads((directory / "compare-visual-scan-fixtures.json").read_text(encoding="utf-8"))
    for fixture in fixtures:
        width, height = fixture["size"]
        before = bytes([255]) * width * height * 4
        after = bytearray(before)
        for edit in fixture["edits"]:
            x, y = edit["coordinate"]
            offset = 4 * (y * width + x)
            after[offset:offset+4] = bytes(edit["rgba"])
        assert compare(before, after, width) == fixture["expected"], fixture["name"]

    paths = [output / "before.pdf", output / "after.pdf"]
    for index, file in enumerate(paths):
        if not file.exists():
            build(file, after=bool(index))
    before_text, before_pages = inspect(paths[0])
    after_text, after_pages = inspect(paths[1])
    assert before_text == after_text
    for page, (before_rgb, after_rgb) in enumerate(zip(before_pages, after_pages)):
        before, after = opaque_rgba(before_rgb), opaque_rgba(after_rgb)
        expected = {"bounds": [30, 60, 90, 100], "changedPixels": 2400} if page == 0 else None
        assert compare(before, after, 240) == expected
        (output / f"before-{page}.rgba").write_bytes(before)
        (output / f"after-{page}.rgba").write_bytes(after)
    print(f"SQLite and two independent PDF readers verified {len(fixtures) + len(before_pages)} scan fixtures.")


if __name__ == "__main__":
    main()
