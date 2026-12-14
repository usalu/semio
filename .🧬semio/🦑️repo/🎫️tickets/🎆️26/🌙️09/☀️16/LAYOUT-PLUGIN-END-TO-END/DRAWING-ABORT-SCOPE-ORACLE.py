import json
import sqlite3
import sys
with open(sys.argv[1], encoding="utf-8") as file:
    aborts = json.load(file)
with open(sys.argv[2], encoding="utf-8") as file:
    pointer = json.load(file)
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE active(window TEXT, surface TEXT, pointer INTEGER)")
    def scope(window, surface, pointer):
        found, = db.execute("SELECT EXISTS(SELECT 1 FROM active WHERE window = ? AND surface = ? AND pointer = ?)", (window, surface, pointer)).fetchone()
        return "partial" if found else "none"
    for row in aborts:
        assert scope("sheet", "layout.play.blueprint", row["pointer"]) == row["scope"]
    db.execute("INSERT INTO active VALUES ('sheet','layout.play.blueprint',7)")
    for row in pointer:
        expected = "partial" if row["matches"] else "none"
        assert scope(row["window"], row["surface"], row["pointer"]) == expected
        if row["matches"]:
            db.execute("DELETE FROM active WHERE window = ? AND surface = ? AND pointer = ?", (row["window"], row["surface"], row["pointer"]))
            assert scope(row["window"], row["surface"], row["pointer"]) == "none"
            db.execute("INSERT INTO active VALUES ('sheet','layout.play.blueprint',7)")
print(f"{len(aborts)+len(pointer)} exact abort and pointer cases")
