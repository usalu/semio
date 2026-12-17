import {test,expect} from 'bun:test';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,statSync,readdirSync} from 'node:fs';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {join,resolve} from 'node:path';
import Ajv from 'ajv';

const library=resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library');
const landPath=join(library,'🏗️build/🚉️land/🟦️.ts');
const generated=fileURLToPath(new URL('./🗑️generated/',import.meta.url));
const fragment=readFileSync(fileURLToPath(new URL('./land-packed-generation-boundary-dec13.ts',import.meta.url)),'utf8');
const implementation=readFileSync(join(generated,'gl.ts'),'utf8')+'\n'+fragment+'\nexport {checkedPackedGenerationV1,readLandStageGenerationFileV1};\n';
Bun.plugin({name:'Private packed Land boundary',setup(builder){
 builder.onLoad({filter:new RegExp('^'+RegExp.escape(landPath)+'$','u')},()=>({contents:implementation,loader:'ts'}));
}});
const land=await import(pathToFileURL(landPath).href);
const sha=(bytes:Uint8Array|string)=>createHash('sha256').update(bytes).digest('hex');

test('packed checked boundary matches the physical stage generation and fails closed',()=>{
 const dir=mkdtempSync(join(generated,'pg-')),root=join(dir,'root'),stage=join(dir,'stage');
 try{
  mkdirSync(root);writeFileSync(join(root,'keep'),'same');writeFileSync(join(root,'edit'),'base');
  land.landCheckoutV1(root,stage,['keep','edit','new'],{lane:'agent',title:'Packed witness'},root);
  land.withLandStageWriterV1(stage,()=>{writeFileSync(join(stage,'tree/edit'),'changed');writeFileSync(join(stage,'tree/new'),'added')});
  const stageManifest=JSON.parse(readFileSync(join(stage,'stage.json'),'utf8'));
  const schema=JSON.parse(readFileSync(join(generated,'gd-land-schema.json'),'utf8'));
  expect(new Ajv({strict:false}).compile({...schema,$ref:'#/definitions/Stage'})(stageManifest)).toBe(true);
  const physical=land.landStageGenerationV1(root,stage,undefined);
  const values={keep:Buffer.from('same'),edit:Buffer.from('changed'),new:Buffer.from('added')};
  const rows=Object.keys(stageManifest.bases).sort().map(path=>({path,base:stageManifest.bases[path],after:sha(values[path]),bytes:values[path].length,executable:false,changed:stageManifest.bases[path]!==sha(values[path])}));
  const blobs=new Map(rows.filter(row=>row.changed).map(row=>[row.after,values[row.path]]));let checks=0;
  const source={roster:()=>[...blobs.keys()],read:(digest,maximum)=>{const bytes=blobs.get(digest);if(!bytes||bytes.length>maximum)throw Error('missing');return bytes},
   verifyUnchangedBase:(path,digest,executable,length)=>sha(readFileSync(join(root,path)))===digest&&statSync(join(root,path)).size===length&&Boolean(statSync(join(root,path)).mode&0o111)===executable,
   checkCustody:()=>{checks++}};
  const take=(input=rows,reader=source,pin=physical.digest)=>land.withLandStageWriterV1(stage,()=>land.checkedPackedGenerationV1(root,stageManifest,input,reader,pin));
  const packed=take();expect(packed.digest).toBe(physical.digest);expect(packed.edits.map(edit=>[edit.path,edit.after,edit.executable])).toEqual(physical.edits.map(edit=>[edit.path,edit.after,edit.executable]));
  expect(checks).toBeGreaterThan(rows.length);values.edit.fill(120);expect(Buffer.from(packed.edits.find(edit=>edit.path==='edit').bytes).toString()).toBe('changed');
  expect(()=>take()).toThrow('digest mismatch');values.edit=Buffer.from('changed');blobs.set(sha(values.edit),values.edit);
  expect(()=>take(rows,source,'0'.repeat(64))).toThrow('pinned digest');
  expect(()=>take([...rows,rows[0]])).toThrow('inventory');
  expect(()=>take(rows,{...source,roster:()=>[]})).toThrow('roster');
  expect(()=>take(rows,{...source,read:()=>Buffer.alloc(100)})).toThrow('length mismatch');
  const wrongMode=rows.map(row=>row.path==='keep'?{...row,executable:true}:row);
  expect(()=>take(wrongMode)).toThrow('mode not authenticated');
  const wrongLength=rows.map(row=>row.path==='keep'?{...row,bytes:row.bytes+1}:row);
  expect(()=>take(wrongLength)).toThrow('not authenticated');
  expect(()=>take(rows,{...source,checkCustody:()=>{throw Error('custody lost')}})).toThrow('custody lost');
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test.each([['ldp',183,168],['ldp2',184,169],['ldp3',186,171],['ldp4',187,172],['ldp5',197,182],['ldp6',205,190]])('%s digest-named proposal blobs refuse absent base authority and encode deterministically',(label,count,changed)=>{
 const stageRoot=join(generated,label),blobRoot=join(stageRoot,'b'),root=process.cwd();
 const original=readFileSync(join(stageRoot,'stage.json'));
 const mapping=JSON.parse(readFileSync(join(stageRoot,'mapping.json'),'utf8'));
 const stage={...JSON.parse(original.toString()),workspace:land.landStageWorkspaceV1(root)};
 const rows=mapping.rows;expect(rows.length).toBe(count);
 const source={roster:()=>readdirSync(blobRoot),read:(digest,maximum)=>land.readLandStageGenerationFileV1(join(blobRoot,digest),maximum).bytes,
  verifyUnchangedBase:()=>false,checkCustody:()=>{}};
 expect(()=>land.withLandStageWriterV1(stageRoot,()=>land.checkedPackedGenerationV1(root,stage,rows,source,undefined))).toThrow('not authenticated');
 const fixture={...source,verifyUnchangedBase:(_path,_digest,executable)=>executable===false};
 const output=land.withLandStageWriterV1(stageRoot,()=>land.checkedPackedGenerationV1(root,stage,rows,fixture,undefined));
 expect(output.edits.length).toBe(changed);
 const oracle=JSON.parse(readFileSync(join(generated,'land-packed-encoding-oracle-'+label+'-dec13.json'),'utf8'));
 expect(oracle.fixture_only).toBe(true);expect(oracle.workspace).toBe(stage.workspace);expect(output.digest).toBe(oracle.digest);
 const ordered=Object.keys(stage.bases).sort();
 const payload=rows.filter(row=>row.changed).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0).map(row=>[row.path,row.base,row.after,row.executable,row.bytes]);
 expect(output.digest).toBe(sha(JSON.stringify([1,stage.workspace,stage.id,stage.lane,stage.title,ordered.map(path=>[path,stage.bases[path]]),payload])));
 expect(readFileSync(join(stageRoot,'stage.json')).equals(original)).toBe(true);
});
