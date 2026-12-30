from pathlib import Path
import json
import sqlite3

root = Path.cwd()
editor = next(root.glob("✏️s/*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor"))
fixture = json.loads(next(editor.glob("*tests/*fixtures/rule-toggle-controls.json")).read_text())
source = next(editor.glob("*panels/*inspection/*.rs")).read_text()
section = source.split("Inspected::Rules => {", 1)[1].split("    Ok(out)", 1)[0]
assert 'select_field(name, caption, if enabled { "true" } else { "false" }, &toggles, "change-rules", &[("field", name)])' in section
assert 'control.accessibility.label = Some(label(caption)?)' in source.split("fn select_field", 1)[1].split("fn objective_field", 1)[0]

with sqlite3.connect(":memory:") as db:
    db.executescript("""
      create table options(value integer primary key check(value in (0, 1)), en text, de text);
      create table controls(field text primary key, en text, de text, enabled integer);
    """)
    db.executemany("insert into options values(?, ?, ?)", [
        (entry["value"] == "true", entry["en"], entry["de"]) for entry in fixture["options"]
    ])
    db.executemany("insert into controls values(?, ?, ?, ?)", [
        (entry["field"], entry["en"], entry["de"], entry["enabled"]) for entry in fixture["controls"]
    ])
    for field, en, de, selected, off_en, off_de, on_en, on_de in db.execute("""
        select c.field,c.en,c.de,case c.enabled when 0 then 'false' else 'true' end,
               off.en,off.de,active.en,active.de
        from controls c join options off on off.value=0 join options active on active.value=1
    """):
        assert f'("{field}", say("{en}", "{de}"), rules.' in section
        assert f'("false", say("{off_en}", "{off_de}"))' in section
        assert f'("true", say("{on_en}", "{on_de}"))' in section
        assert selected == str(next(row["enabled"] for row in fixture["controls"] if row["field"] == field)).lower()
print("4 spatial rule choices, 2 locales, canonical change values: ok")
