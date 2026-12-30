import {readFile,writeFile} from 'node:fs/promises';import {parsePatch,applyPatch,createTwoFilesPatch} from 'diff';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/',old='/Users/ueli/.l/3f08/c/159c5b290851/',fresh='/Users/ueli/.l/3f08/c/e4eedb829d55/';
const patch=await readFile(dir+'door-sqlite-rebased.patch','utf8'),cells='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/📏️cells/🔣️.json';
let output='',changed=0;
for(const h of parsePatch(patch)){
 const path=h.newFileName?.replace(/^b\//,'');if(!path||h.oldFileName?.replace(/^a\//,'')!==path)throw Error('unexpected path');
 const current=await readFile(fresh+path,'utf8');let next:string;
 if(path===cells){
  const prior=await readFile(old+path,'utf8'),amended=applyPatch(prior,h,{fuzzFactor:0});if(amended===false)throw Error('prior census does not match');
  const a=JSON.parse(prior),b=JSON.parse(amended),c=JSON.parse(current);const by=(v:any[])=>new Map(v.map(row=>[row.case,row]));const before=by(a.cases),added=by(b.cases);
  if(before.size!==a.cases.length||added.size!==b.cases.length||c.cases.length!==before.size)throw Error('case identities differ');
  for(const now of c.cases){const x:any=before.get(now.case),y:any=added.get(now.case);if(!x||!y)throw Error('case missing '+now.case);
   const aa=new Map(x.tables.map((v:any)=>[v.table,v]));const bb=new Map(y.tables.map((v:any)=>[v.table,v]));const cc=new Map(now.tables.map((v:any)=>[v.table,v]));
   for(const [name,value] of bb as Map<string,any>){if(aa.has(name)){if(JSON.stringify(aa.get(name))!==JSON.stringify(value))throw Error('unrelated table modified '+name);}else{if(cc.has(name)||!['energy_door','energy_door_vertex'].includes(name))throw Error('unexpected table '+name);now.tables.push(value);}}
   for(const name of aa.keys())if(!bb.has(name))throw Error('prior table removed '+name);
   now.tables.sort((x:any,y:any)=>x.table.localeCompare(y.table));now.rows+=y.rows-x.rows;now.semanticBytes+=y.semanticBytes-x.semanticBytes;
   if(now.rows!==now.tables.reduce((sum:number,t:any)=>sum+t.rows,0)||now.semanticBytes!==now.tables.reduce((sum:number,t:any)=>sum+t.semanticBytes,0))throw Error('census total mismatch');
  }
  next=JSON.stringify(c,null,2)+'\n';
 }else{const value=applyPatch(current,h,{fuzzFactor:0});if(value===false)throw Error('unreconciled source '+path);next=value;}
 output+=createTwoFilesPatch('a/'+path,'b/'+path,current,next,'','',{context:3});changed++;
}
await writeFile(dir+'door-sqlite-e4ee.patch',output);console.log('Rebased',changed,'SQLite files; preserved fresh census rows and unrelated air/portable fields.');
