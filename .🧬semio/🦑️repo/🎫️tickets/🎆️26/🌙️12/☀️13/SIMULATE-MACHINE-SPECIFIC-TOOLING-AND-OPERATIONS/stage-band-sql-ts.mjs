import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🗄️.sql',s=>{let names=['kerf','blade_width','minimum_radius','throat_depth','max_cut_height','path0_x','path0_y','path1_x','path1_y','path2_x','path2_y'];let scalars=names.map(n=>n+' REAL').join(', '),words=names.map(n=>n+'_ieee754_bits INTEGER NOT NULL, '+n+'_numeric_class TEXT NOT NULL').join(', ');return s+'CREATE TABLE process3_recipe_band_saw_curve (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), kerf TEXT NOT NULL, blade_width TEXT NOT NULL, minimum_radius TEXT NOT NULL, throat_depth TEXT NOT NULL, max_cut_height TEXT NOT NULL);\nCREATE TABLE process3_measure_band_saw_curve (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), '+scalars+', '+words+');\n';});
await edit('🟦️.ts',s=>{
 s=rep(s,'"process3_recipe_air_bend","process3_measure_air_bend"]as const','"process3_recipe_air_bend","process3_measure_air_bend","process3_recipe_band_saw_curve","process3_measure_band_saw_curve"]as const');
 s=rep(s,',6,14,9,23];',',6,14,9,23,7,35];');
 s=rep(s,'52:poseColumns};','52:poseColumns,54:Array.from({length:11},(_,i)=>({index:i+2,width:64 as const}))};');
 s=rep(s,'case"airBend":await put(51,','case"bandSawCurve":await put(53,[id,v.kerf,v.bladeWidth,v.minimumRadius,v.throatDepth,v.maxCutHeight]);break;case"airBend":await put(51,');
 s=rep(s,'case"airBend":await put(52,','case"bandSawCurve":await put(54,[measure,bits(step.measure.kerf),bits(step.measure.bladeWidth),bits(step.measure.minimumRadius),bits(step.measure.throatDepth),bits(step.measure.maxCutHeight),...step.measure.path.flat().map(bits)]);break;case"airBend":await put(52,');
 s=rep(s,'case"airBend":{const r=this.one(51,id)!;', 'case"bandSawCurve":{const r=this.one(53,id)!;return{recipe,kerf:t(r,2),bladeWidth:t(r,3),minimumRadius:t(r,4),throatDepth:t(r,5),maxCutHeight:t(r,6)}}case"airBend":{const r=this.one(51,id)!;');
 s=rep(s,'case"airBend":{const r=rows.one(52,m.rowid)!;', 'case"bandSawCurve":{const r=rows.one(54,m.rowid)!;measure={measure:"bandSawCurve",kerf:f(r,2,54),bladeWidth:f(r,3,54),minimumRadius:f(r,4,54),throatDepth:f(r,5,54),maxCutHeight:f(r,6,54),path:[[f(r,7,54),f(r,8,54)],[f(r,9,54),f(r,10,54)],[f(r,11,54),f(r,12,54)]],pose:p};break}case"airBend":{const r=rows.one(52,m.rowid)!;');return s;
});
await fs.writeFile(new URL('./band-sql-ts.patch',import.meta.url),patches.join(''));console.log('DDL and TS staged');
