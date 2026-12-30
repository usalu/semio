import {readFile,writeFile} from 'node:fs/promises';
import {parsePatch,applyPatch,createTwoFilesPatch} from 'diff';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END';
const path='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/📏️cells/🔣️.json';
const draft=await readFile(dir+'/door-sqlite.patch','utf8');const patch=parsePatch(draft).find(p=>p.newFileName?.replace(/^b\//,'')===path);if(!patch)throw Error('missing patch');
const old=await readFile('/Users/ueli/.l/3f08/c/9f7756cd74e3/'+path,'utf8'),current=await readFile('/Users/ueli/.l/3f08/c/159c5b290851/'+path,'utf8');
const amended=applyPatch(old,patch,{fuzzFactor:0});if(amended===false)throw Error('original draft base mismatch');
const a=JSON.parse(old),b=JSON.parse(amended),c=JSON.parse(current);if(a.cases.length!==b.cases.length||a.cases.length!==c.cases.length)throw Error('case count');
for(let i=0;i<a.cases.length;i++){const [prior,target,now]=[a.cases[i],b.cases[i],c.cases[i]];if(prior.case!==target.case||prior.case!==now.case)throw Error('case identity');
 const pa=new Map(prior.tables.map((v:any)=>[v.table,v]));const pb=new Map(target.tables.map((v:any)=>[v.table,v]));const pc=new Map(now.tables.map((v:any)=>[v.table,v]));
 for(const [name,value] of pb as Map<string,any>){const before:any=pa.get(name);if(before){if(JSON.stringify(before)!==JSON.stringify(value))throw Error('existing table changed '+name);}else {if(pc.has(name)||!['energy_door','energy_door_vertex'].includes(name))throw Error('new table conflict '+name);now.tables.push(value);}}
 for(const name of pa.keys())if(!pb.has(name))throw Error('removed table '+name);
 now.tables.sort((x:any,y:any)=>x.table.localeCompare(y.table));now.rows+=target.rows-prior.rows;now.semanticBytes+=target.semanticBytes-prior.semanticBytes;
 if(now.rows!==now.tables.reduce((n:number,t:any)=>n+t.rows,0)||now.semanticBytes!==now.tables.reduce((n:number,t:any)=>n+t.semanticBytes,0))throw Error('census sum');
}
const changed=JSON.stringify(c,null,2)+'\n';const start=draft.indexOf('--- a/'+path);if(start<0)throw Error('missing section');const end=draft.indexOf('\n--- a/',start+1);const updated=draft.slice(0,start)+createTwoFilesPatch('a/'+path,'b/'+path,current,changed,'','',{context:3})+(end<0?'':draft.slice(end));
await writeFile(dir+'/door-sqlite-rebased.patch',updated);console.log('Rebased',c.cases.length,'census cases without changing current source; original draft remains untouched.');
