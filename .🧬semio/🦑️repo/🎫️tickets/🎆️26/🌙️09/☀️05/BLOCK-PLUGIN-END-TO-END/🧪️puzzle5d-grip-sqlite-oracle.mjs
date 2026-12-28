import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const root="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/";
const ddl=readFileSync(root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql","utf8");
const fixture=JSON.parse(readFileSync(root+"🔨️modules/♻️rewriting/🧪️tests/🔣️grip-geometry.json"));
const db=new Database(":memory:",{safeIntegers:true});db.exec(ddl);
const columns=db.query("PRAGMA table_info(puzzle5_grip_template)").all();assert.equal(columns.length,40);
const names=columns.slice(1).map(column=>column.name);assert.deepEqual(names.slice(-6),["angle_2d","angle_2d_ieee754_bits","angle_2d_numeric_class","radius_2d","radius_2d_ieee754_bits","radius_2d_numeric_class"]);
const numbers={t:fixture.template.t,radius:fixture.template.radius,angle_2d:fixture.template.angle2d,radius_2d:fixture.template.radius2d};
const bits=value=>{const b=new ArrayBuffer(8);const v=new DataView(b);v.setFloat64(0,value,false);return v.getBigInt64(0,false)};
function cell(name){if(name==='part_kind_id')return 1n;if(name==='ordinal')return 0n;if(['template_id','name','label','description','icon'].includes(name))return name==='template_id'?fixture.template.id:'';if(name==='grip_kind')return fixture.template.gripKind;if(name==='mandatory')return null;const root=name.replace(/_ieee754_bits$|_numeric_class$/,'');const value=numbers[root]??0;if(name.endsWith('_ieee754_bits'))return bits(value);if(name.endsWith('_numeric_class'))return 'finite';return value;}
const sql='INSERT INTO puzzle5_grip_template ('+names.join(',')+') VALUES ('+names.map(()=>'?').join(',')+')';db.query(sql).run(...names.map(cell));
const row=db.query('SELECT angle_2d,angle_2d_ieee754_bits,angle_2d_numeric_class,radius_2d,radius_2d_ieee754_bits,radius_2d_numeric_class,radius FROM puzzle5_grip_template').get();
assert.equal(row.angle_2d,fixture.template.angle2d);assert.equal(row.radius_2d,fixture.template.radius2d);assert.equal(row.radius,fixture.template.radius);assert.equal(row.angle_2d_ieee754_bits,bits(fixture.template.angle2d));assert.equal(row.radius_2d_ieee754_bits,bits(fixture.template.radius2d));assert.equal(row.angle_2d_numeric_class,'finite');assert.equal(row.radius_2d_numeric_class,'finite');db.close();
console.log('SQLite schema and independent asymmetric physical row passed; no Rust codec executed');
