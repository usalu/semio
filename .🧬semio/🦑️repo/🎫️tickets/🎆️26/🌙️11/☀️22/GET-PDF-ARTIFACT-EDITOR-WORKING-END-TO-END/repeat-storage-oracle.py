"""🔎️ SQLite reference for opaque repeat-restore archive selection."""
import json
from pathlib import Path
import sqlite3

law = json.loads((Path(__file__).parent / "repeat-storage-vectors.json").read_text(encoding="utf-8"))
for case in law["cases"]:
    rows = case.get("rows")
    if rows is None:
        gen = case["generate"]
        rows = [{"key": gen["prefix"] + str(index), "hex": gen["hex"]} for index in range(gen["count"])]
    db = sqlite3.connect(":memory:")
    db.execute("create table archives (ordinal integer, key blob, size integer)")
    db.execute("create table excluded (key blob primary key)")
    db.executemany("insert into excluded values (?)", [(key.encode(),) for key in case["exclude"]])
    for index, row in enumerate(rows):
        size = row.get("length", len(bytes.fromhex(row.get("hex", ""))))
        db.execute("insert into archives values (?,?,?)", (index, row["key"].encode(), size))
    if case["target"] is None:
        entries = db.execute("""
            select key,size from archives
             where instr(key,x'00')>0 and substr(key,1,5)!=x'626c6f6200'
               and substr(key,-24)!=cast(? as blob)
               and not exists(select 1 from excluded where excluded.key=archives.key)
             order by ordinal
        """, ("\0os.config.local-catalog",)).fetchall()
    else:
        entries = db.execute("select key,size from archives where key=?", (case["target"].encode(),)).fetchall()
    if len(entries) > 32:
        assert case.get("error") == "Too many candidate archives", case
        db.close()
        continue
    chosen = sorted((entry for entry in entries if entry[1] > 0), key=lambda entry: -entry[1])
    if chosen and chosen[0][1] > 128*1024*1024:
        assert case.get("error") == "Archive exceeds", case
    else:
        assert (chosen[0][0].decode() if chosen else None) == case.get("expect"), case
    db.close()
db = sqlite3.connect(":memory:")
for row in law["mirrorCases"]:
    actual = db.execute("select case when ?1 is null or ?1='generic' then ?2 when ?1='published' and ?4=?5 then ?3 else null end",
                        (row["state"],row["top"],row["staged"],row["aggregate"],row["stagedAggregate"])).fetchone()[0]
    assert actual == row["expect"], row
db.close()
print("SQLite independently checked", len(law["cases"]), "opaque selection and", len(law["mirrorCases"]), "folder-state vectors")
