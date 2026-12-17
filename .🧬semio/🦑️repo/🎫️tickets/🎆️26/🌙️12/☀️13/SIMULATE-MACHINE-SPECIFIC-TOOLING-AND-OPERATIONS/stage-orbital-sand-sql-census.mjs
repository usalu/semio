import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/",plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};async function edit(part,fn){let path=root+part,before=await readFile(path,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([path,before,after]);}
await edit("🧫️fixtures/🔣️.json",b=>{let a='    "process3_recipe_jointer_pass": 18';return once(b,a,a+',\n    "process3_measure_orbital_sand": 77,\n    "process3_recipe_orbital_sand": 14')});
await edit("🧫️fixtures/🚦️public/🔣️.json",b=>once(b,'"domainTables": 89','"domainTables": 91'));
await edit("🚦️public/🟦️.ts",b=>once(b,'"domainTables":89','"domainTables":91'));
await edit("🦀️.rs",b=>once(b,'assert_eq!(database.tables.len(), 89);','assert_eq!(database.tables.len(), 91);'));
export {plannedEdits};console.log("Orbital independent SQL table census staged");
