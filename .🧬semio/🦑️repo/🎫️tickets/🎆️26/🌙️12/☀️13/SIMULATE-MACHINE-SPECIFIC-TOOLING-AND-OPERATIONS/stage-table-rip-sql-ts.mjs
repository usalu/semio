import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/",fields=Object.keys(JSON.parse(await readFile(import.meta.dir+"/table-rip-cut.json","utf8")).cases[0].tool),snake=s=>s.replace(/[A-Z]/g,x=>"_"+x.toLowerCase()),columns=[...fields.map(snake),"station","fence","feed_start","feed_end"],recipe=columns.slice(0,19),once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},edits=[];
async function edit(n,fn){let path=root+n,before=await readFile(path,"utf8");edits.push([path,before,fn(before)]);}
await edit("🗄️.sql",s=>s+'CREATE TABLE process3_measure_table_rip (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), '+columns.map(n=>n+' REAL').join(', ')+', '+columns.map(n=>n+'_ieee754_bits INTEGER NOT NULL, '+n+'_numeric_class TEXT NOT NULL').join(', ')+');\nCREATE TABLE process3_recipe_table_rip (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), '+recipe.map(n=>n+' TEXT NOT NULL').join(', ')+');\n');
await edit("🟦️.ts",s=>{
 let a='"process3_recipe_diamond_wire_crosscut"]as const';
 if(!s.includes('"process3_recipe_cold_saw_crosscut"'))s=once(s,a,'"process3_recipe_diamond_wire_crosscut","process3_measure_cold_saw_crosscut","process3_recipe_cold_saw_crosscut"]as const');
 a='"process3_recipe_cold_saw_crosscut"]as const';s=once(s,a,'"process3_recipe_cold_saw_crosscut","process3_measure_table_rip","process3_recipe_table_rip"]as const');
 let lengths=s.match(/const widths=\[([^\]]+)\]/);if(!lengths)lengths=s.match(/const columnCounts=\[([^\]]+)\]/);
 if(!lengths){let match=s.match(/\[[0-9,]+53,18\]/);assert(match);s=once(s,match[0],match[0].slice(0,-1)+",83,28,71,21]");}else {let values=lengths[1].split(",");if(values.length===77)values.push("83","28");assert.equal(values.length,79);values.push("71","21");s=once(s,lengths[0],lengths[0].replace(lengths[1],values.join(",")));}
 a='77:Array.from({length:27},(_,i)=>({index:i+2,width:64 as const}))};';s=once(s,a,'77:Array.from({length:27},(_,i)=>({index:i+2,width:64 as const})),79:Array.from({length:23},(_,i)=>({index:i+2,width:64 as const}))};');
 a='case"diamondWireCrosscut":await put(76,';s=once(s,a,'case"tableRip":await put(80,[id,'+fields.map(x=>'v.'+x).join(',')+']);break;'+a);
 a='&&step.measure.measure!=="coldSawCrosscut")await poseRow';s=once(s,a,'&&step.measure.measure!=="coldSawCrosscut"&&step.measure.measure!=="tableRip")await poseRow');
 a='case"diamondWireCrosscut":await put(75,';s=once(s,a,'case"tableRip":await put(79,[measure,'+fields.map(x=>'bits(step.measure.'+x+')').join(',')+',bits(step.measure.station),bits(step.measure.fence),...step.measure.feed.map(bits)]);break;'+a);
 a='case"diamondWireCrosscut":{const r=this.one(76,id)!';s=once(s,a,'case"tableRip":{const r=this.one(80,id)!;return{recipe,'+fields.map((x,i)=>x+':t(r,'+(i+2)+')').join(',')+'}}'+a);
 a='if(t(m,2)==="diamondWireCrosscut"){';s=once(s,a,'if(t(m,2)==="tableRip"){if(rows.one(28,m.rowid,false))throw Error("table rip has no pose");const r=rows.one(79,m.rowid)!,enabled=i(step,6);if(enabled!==0n&&enabled!==1n)throw Error("Process3d boolean differs");stepPayloads.push({id:t(step,3),label:t(step,4),input:t(step,5),enabled:enabled===1n,origin:origin?{machineId:t(origin,2),capabilityId:t(origin,3)}:undefined,measure:{measure:"tableRip",'+fields.map((x,i)=>x+':f(r,'+(i+2)+',79)').join(',')+',station:f(r,21,79),fence:f(r,22,79),feed:[f(r,23,79),f(r,24,79)]}});continue}'+a);
 new Bun.Transpiler({loader:"ts"}).transformSync(s);return s;
});
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Table rip TypeScript SQLite preview reserves 77/78 for cold, 79/80 for rip.");
