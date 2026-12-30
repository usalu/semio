import {readFile} from 'node:fs/promises';
import {applyPatch,parsePatch} from 'diff';
import Ajv from 'ajv';
const ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END';
const manifest=JSON.parse(await readFile(ticket+'/🗑️generated/central-air-fixture-manifest.json','utf8'));
const path='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/⚡️model/🔣️.json';
const patches=parsePatch(await readFile(ticket+'/door-schema.patch','utf8'));
const patch=patches.find(p=>p.newFileName?.replace(/^b\//,'')===path);if(!patch)throw Error('Missing door schema patch');
const updated=applyPatch(await readFile(path,'utf8'),patch,{fuzzFactor:0});if(updated===false)throw Error('Draft schema no longer applies');
const validate=new Ajv({strict:false,allErrors:true}).compile(JSON.parse(updated));
const failures=[];const rows=manifest.rows.filter((row:any)=>!row.valid);let empty=0,one=0,two=0;
for(const row of rows){const fixture=JSON.parse(await readFile(row.path,'utf8'));const model=fixture.model;model.air_system_designs=[];if(model.doors.length===0)empty++;else if(model.doors.length===1)one++;else if(model.doors.length===2)two++;if(!validate(model))failures.push({path:row.path,errors:validate.errors});}
console.log(JSON.stringify({scanned:rows.length,empty,one,two,invalid:failures.length,failures:failures.slice(0,5)},null,2));if(failures.length)process.exitCode=1;
