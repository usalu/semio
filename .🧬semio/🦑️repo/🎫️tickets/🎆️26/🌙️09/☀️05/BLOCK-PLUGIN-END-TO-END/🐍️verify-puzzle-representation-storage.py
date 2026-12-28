"""🧪️ Check ordered Block representation rows against the actual Puzzle 5D SQLite schema."""

from contextlib import closing
import json
from pathlib import Path
import sqlite3

FIXTURE = Path("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json")
SCHEMA = Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql")


def main():
    """📦️ Reopen an independent SQLite database and verify the wire's catalog geometry."""
    wire = json.loads(FIXTURE.read_bytes())["wire"]
    kind = wire["partKind"]
    with closing(sqlite3.connect(":memory:")) as database:
        database.executescript(SCHEMA.read_text())
        database.execute("PRAGMA foreign_keys=ON")
        with database:
            database.execute("INSERT INTO puzzle5_document VALUES (1, 'puzzle.5d', 'gallery', NULL, '')")
            database.execute("INSERT INTO puzzle5_catalog_extra VALUES (1, 1)")
            database.execute(
                """INSERT INTO puzzle5_part_kind VALUES (1, 1, 0, ?, ?, ?, ?, ?, '', ?, 0)""",
                (kind["id"], kind["name"], kind["label"], kind["description"], kind["icon"] or "", kind["unit"] or ""),
            )
            for position, row in enumerate(wire["representations"]):
                database.execute(
                    "INSERT INTO puzzle5_representation VALUES (?, 1, ?, ?, ?, ?, '', ?, ?)",
                    (position + 1, position, row["id"], row["name"], row["url"] or "", row["lod"], row["description"]),
                )
                database.executemany(
                    "INSERT INTO puzzle5_representation_tag (representation_id, ordinal, tag) VALUES (?, ?, ?)",
                    ((position + 1, order, tag) for order, tag in enumerate(row["tags"])),
                )
            width = wire["presentation2d"]["width"]["bits"]
            width_bits = int.from_bytes(bytes.fromhex(width), "big", signed=True)
            database.execute(
                """INSERT INTO puzzle5_kind_presentation_2d
                (part_kind_id, width, width_ieee754_bits, width_numeric_class)
                VALUES (1, 0.0, ?, 'finite')""", (width_bits,),
            )
        packed = database.serialize()
    with closing(sqlite3.connect(":memory:")) as reopened:
        reopened.deserialize(packed)
        assert not reopened.execute("PRAGMA foreign_key_check").fetchall()
        found = []
        for row in reopened.execute(
            "SELECT id, representation_id, name, url, lod, description FROM puzzle5_representation ORDER BY ordinal"
        ):
            handle, identity, name, url, lod, description = row
            tags = [record[0] for record in reopened.execute(
                "SELECT tag FROM puzzle5_representation_tag WHERE representation_id=? ORDER BY ordinal", (handle,)
            )]
            found.append(dict(id=identity, name=name, url=url or None, lod=lod, description=description, tags=tags))
        assert found == wire["representations"], found
        selected = reopened.execute(
            "SELECT url FROM puzzle5_representation WHERE url <> '' ORDER BY ordinal LIMIT 1"
        ).fetchone()
        assert selected == (wire["representations"][1]["url"],), selected
        assert reopened.execute(
            "SELECT width_ieee754_bits FROM puzzle5_kind_presentation_2d"
        ).fetchone() == (width_bits,)
    print("SQLite preserved the ordered representation rows and signed-zero word across reopen")


if __name__ == "__main__":
    main()
