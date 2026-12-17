import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🗄️.sql',s=>s+'CREATE TABLE process3_measure_place_member (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), width REAL, depth REAL, height REAL, material TEXT NOT NULL, width_ieee754_bits INTEGER NOT NULL, width_numeric_class TEXT NOT NULL, depth_ieee754_bits INTEGER NOT NULL, depth_numeric_class TEXT NOT NULL, height_ieee754_bits INTEGER NOT NULL, height_numeric_class TEXT NOT NULL);\n');
await edit('🟦️.ts',s=>{
 s=rep(s,'"process3_recipe_through_profile","process3_measure_through_profile"]as const','"process3_recipe_through_profile","process3_measure_through_profile","process3_measure_place_member"]as const');
 s=rep(s,',6,12,10,34];',',6,12,10,34,12];');
 s=rep(s,'58:Array.from({length:10},(_,i)=>({index:i+4,width:64 as const}))};','58:Array.from({length:10},(_,i)=>({index:i+4,width:64 as const})),59:[{index:2,width:64},{index:3,width:64},{index:4,width:64}]};');
 s=rep(s,'case"throughProfile":await put(58,','case"placeMember":await put(59,[measure,bits(step.measure.width),bits(step.measure.depth),bits(step.measure.height),step.measure.material]);break;case"throughProfile":await put(58,');
 s=rep(s,'case"throughProfile":{const r=rows.one(58,m.rowid)!', 'case"placeMember":{const r=rows.one(59,m.rowid)!;measure={measure:"placeMember",width:f(r,2,59),depth:f(r,3,59),height:f(r,4,59),material:oneOf(t(r,5),["concrete","freshConcrete","mildSteel","timber"],"member material"),pose:p};break}case"throughProfile":{const r=rows.one(58,m.rowid)!');return s;
});
await fs.writeFile(new URL('./member-sql-ts.patch',import.meta.url),patches.join(''));console.log('member SQL and TS staged');
