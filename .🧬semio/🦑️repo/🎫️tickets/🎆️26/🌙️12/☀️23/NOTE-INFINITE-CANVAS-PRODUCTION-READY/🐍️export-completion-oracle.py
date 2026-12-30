import json
import pathlib
import sqlite3

fixture = json.loads((next(parent for parent in pathlib.Path(__file__).resolve().parents if (parent / "✏️s").is_dir()) / "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/💾️save-download/🧪️tests/🔣️export-completion.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table losses (en text, de text)")
phrases = {
    "note.export.image.missing": ("picture file missing", "Bilddatei fehlt"),
    "note.export.png.scaled": ("picture scaled down", "Bild verkleinert"),
    "note.export.image.unreadable": ("picture could not be read", "Bild nicht lesbar"),
    "note.export.pdf.image-format": ("picture format not supported", "Bildformat nicht unterstützt"),
}
for case in fixture["notices"]:
    db.execute("delete from losses")
    db.executemany("insert into losses values (?, ?)", [phrases[code] for code in case["scene"] + case["renderer"]])
    rows = db.execute("select en, de, count(*) from losses group by en, de order by en collate binary, de collate binary").fetchall()
    heading, index = ("Exported with losses", 0) if case["locale"] == "en" else ("Mit Verlusten exportiert", 1)
    actual = heading + ": " + ", ".join(f"{row[index]} ({row[2]})" for row in rows) + "." if rows else None
    assert actual == case["notice"], (case["id"], actual)
    print(case["id"], "ok")
