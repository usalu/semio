import json, pathlib, sqlite3
root = pathlib.Path.cwd()
rows = json.loads((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zone-arm-follow.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? and (? or ?)", (row["source"], row["exact"], row["pristine"])).fetchone()[0]
    assert bool(actual) == row["allowed"], row
print(f"{len(rows)} same-Source and pending-frame cases passed")

rows = json.loads((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zone-post-birth.json").read_text())
for row in rows:
    actual = db.execute("select ? and ?", (row["source"], row["post"])).fetchone()[0]
    assert bool(actual) == row["allowed"], row
print(f"{len(rows)} same-Source and settled-predecessor cases passed")

rows = json.loads((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zone-bind-action.json").read_text())
for row in rows:
    actual = db.execute("select case when not ? then 'refuse' when ? then 'same' when not ? then 'refuse' when not ? or not ? then 'wait' else 'adopt' end", (row["source"],row["exact"],row["pristine"],row["work"],row["copy"])).fetchone()[0]
    assert actual == row["result"], row
print(f"{len(rows)} funded binding-action cases passed")
