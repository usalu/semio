import assert from "node:assert/strict";
import fs from "node:fs";
import {Database} from "bun:sqlite";
import {applyEdits,modify} from "jsonc-parser";

import {plannedEdits as diamond} from "./stage-forstner-press-sqlite.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/",plannedEdits=[],db=new Database(":memory:"),sql=diamond.find(([p])=>p.endsWith("/🗄️.sql"))[2];db.exec(sql);let tables=db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY rowid").all();assert.equal(tables.length,101);
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)},get=part=>{let path=root+part;return [path,fs.readFileSync(path,"utf8")]};
let [path,before]=get("🧫️fixtures/🔣️.json"),after=before,known=JSON.parse(before).tableWidths;for(const {name} of tables){if(Object.hasOwn(known,name))continue;let width=db.query("SELECT * FROM pragma_table_info(?)").all(name).length;after=applyEdits(after,modify(after,["tableWidths",name],width,{formattingOptions:{insertSpaces:true,tabSize:2}}));}assert.equal(Object.keys(JSON.parse(after).tableWidths).length,101);plannedEdits.push([path,before,after]);db.close();
[path,before]=get("🧫️fixtures/🚦️public/🔣️.json");plannedEdits.push([path,before,before.replace(/"domainTables": (?:95|97|99)/,'"domainTables": 101')]);
[path,before]=get("🚦️public/🟦️.ts");plannedEdits.push([path,before,before.replace(/"domainTables":(?:95|97|99)/,'"domainTables":101')]);
[path,before]=get("🦀️.rs");plannedEdits.push([path,before,before.replace(/assert_eq!\(database.tables.len\(\), (?:95|97|99)\);/,'assert_eq!(database.tables.len(), 101);')]);
export {plannedEdits};console.log("Forstner ordered 101-table public and native census staged");
