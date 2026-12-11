"""🧪 Update the Type 5 SQLite witness and admission tests."""
from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot'
for name in ['🗄️.sql', '🦀️.rs', '🟦️.ts']:
    path = base / name
    s = path.read_text(encoding='utf-8')
    s = s.replace('NOT NULL UNIQUE REFERENCES iso16757_', 'NOT NULL REFERENCES iso16757_')
    s = s.replace('"Recognized"', '"recognized"').replace('"NotRecognized"', '"notRecognized"')
    s = s.replace("'Recognized'", "'recognized'").replace("'NotRecognized'", "'notRecognized'")
    path.write_text(s, encoding='utf-8')

path = base / '🧪️tests/🟦️.ts'
s = path.read_text(encoding='utf-8')
s = s.replace('"extension_element","extension_member"];', '"extension_element","extension_member","product_type5","variant_type5"];')
s = s.replace('for(const a of s.catalogue.products){for(const d', 'for(const a of s.catalogue.products){a.type5=null;for(const v of a.variants)v.type5=null;for(const d')
s = s.replace('expect(d.tables.length).toBe(55);for(const t of d.tables)expect(t.rows.length).toBeGreaterThan(0);', 'expect(d.tables.length).toBe(57);for(const t of d.tables)if(!t.name.endsWith("_type5"))expect(t.rows.length).toBeGreaterThan(0);')
s += '''\ntest("ISO16757 explicit Type 5 evidence survives SQLite and refuses incomplete recognition",async()=>{const s=snapshot(),p=s.catalogue.products[0]!,v=p.variants[0]!;p.type5={geometryId:"product-geometry",recognition:{result:"recognized",assessedClassId:"class",assessedGeometryFingerprint:"sha256:abc",assessor:"reviewer",assessedAt:"2026-12-10"}};v.type5={geometryId:"variant-geometry",recognition:{result:"notRecognized",assessedClassId:"class",assessedGeometryFingerprint:"sha256:def",assessor:"second",assessedAt:"2026-12-11"}};const d=await project(s);expect(await restore(d)).toEqual(s);const engine=Database.deserialize(await exportSqliteDatabase(d),{safeIntegers:true});expect(engine.query("SELECT geometry_id,result,assessor FROM iso16757_product_type5").get()).toEqual({geometry_id:"product-geometry",result:"recognized",assessor:"reviewer"});expect(engine.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(await restore(await importSqliteDatabase(engine.serialize()))).toEqual(s);engine.close();const bad=editable(d);bad.tables.find(t=>t.name==="iso16757_product_type5")!.rows[0]!.values[7]=null;await expect(restore(bad)).rejects.toThrow();v.type5.recognition=null;expect(await restore(await project(s))).toEqual(s)});\n'''
path.write_text(s, encoding='utf-8')

contract = base / '🧪️tests/🧫️fixtures/📏️cells/🔣️.json'
data = json.loads(contract.read_text(encoding='utf-8'))
with sqlite3.connect(':memory:') as db:
    db.executescript((base / '🗄️.sql').read_text(encoding='utf-8'))
    data['schemaBytes'] = db.execute("select sum(length(cast(name as blob))+length(cast(sql as blob))) from sqlite_schema where type='table'").fetchone()[0]
    assert db.execute('pragma integrity_check').fetchone()[0] == 'ok'
data['tableCount'] = 57
contract.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
