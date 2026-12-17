import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./build-snapshot-membership.json" with {type:"json"};
import {snapshotHoldCutV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts";
import {snapshotLeaseTakeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const policy={type:"object",additionalProperties:false,required:["version","cases","physical"],properties:{version:{const:1},cases:{type:"array",minItems:12,items:{type:"object",additionalProperties:false,required:["name","rows","pick","want"],properties:{name:{type:"string"},rows:{type:"array",items:{type:"string"}},pick:{type:"array",items:{type:"array",items:[{type:"string"},{enum:["file","directory"]},{type:"boolean"}],minItems:3,maxItems:3}},want:{type:["array","null"]},link:{type:"string"},unhashed:{type:"string"},escaped:{type:"string"}}}},physical:{type:"array",minItems:9,items:{type:"object",additionalProperties:false,required:["name","want"],properties:{name:{type:"string"},want:{type:"boolean"},write:{type:"string"},value:{type:"string"},remove:{type:"string"},directory:{type:"string"},symlink:{type:"string"},wrongDigest:{type:"boolean"}}}}}};
assert.equal(new Ajv().validate(policy,fixture),true);
const db=new Database(":memory:");
const sql=db.query("select value from json_each(?1) where case when ?2 = 'file' then value=?3 else substr(value,1,length(?3)+1)=?3||'/' end order by cast(value as blob)");
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
const scratch=mkdtempSync(join(realpathSync(process.argv[2]!),"bm-")),base=join(scratch,"s"),lane="main",path=join(base,lane+".manifest.json");
mkdirSync(base);
const release=await snapshotLeaseTakeV1(base,lane,".lock");
assert.ok(release);
try{
 for(const row of fixture.cases){
  const packedRows=row.rows.map(file=>{
   const key=row.escaped===file?JSON.stringify(file).replace("é","\\u00e9"):JSON.stringify(file);
   return key+":"+JSON.stringify(["1:2:3:-:"+(row.link===file?"elsewhere":""),row.unhashed===file?null:hash(file)]);
  });
  const bytes='{"version":1,"open":false,"entries":{'+packedRows.join(",")+'}}';
  writeFileSync(path,bytes);
  const held=snapshotHoldCutV1(path);
  try{
   assert.equal(typeof held.extent,"function","packed cut needs bounded lane-held membership reads");
   const selection={version:1,entries:row.pick.map(([path,kind,required])=>({path,kind,required}))};
   const result=await held.extent({base,lane,release},selection,new AbortController().signal);
   if(row.want===null){assert.equal(result,undefined,row.name);continue;}
   const projected=result?.entries.map(entry=>[entry.path,entry.files.map(file=>file.path)]);
   const oracle=row.pick.map(([file,kind])=>[file,(sql.all(JSON.stringify(row.rows),kind,file) as {value:string}[]).map(x=>x.value)]);
   assert.deepEqual(oracle,row.want,row.name);
   assert.deepEqual(projected,row.want,row.name);
   assert.deepEqual(result?.binding,{lane,manifestDigest:hash(bytes)},row.name);
   for(const entry of result!.entries){
    assert.equal(entry.present,entry.files.length>0);
    for(const file of entry.files)assert.deepEqual(file,{path:file.path,sha256:hash(file.path),executable:false});
   }
  }finally{held.close();}
 }
 const root=join(base,lane),sourceRows=["M/a.go","other.txt"],sqlDigest="sha256:"+hash(sourceRows.flatMap(file=>sql.all(JSON.stringify(sourceRows),"file",file).map((row:any)=>row.value+"\0"+hash(row.value)+"\n")).join(""));
 const selected={version:1,entries:[{path:"M",kind:"directory",required:true},{path:"go.work",kind:"file",required:false}]};
 writeFileSync(path,JSON.stringify({version:1,open:false,entries:Object.fromEntries(sourceRows.map(file=>[file,["1:2:3:-:",hash(file)]]))}));
 const exact=snapshotHoldCutV1(path);
 try{
  for(const row of fixture.physical){
   rmSync(root,{recursive:true,force:true});
   const write=(file:string,value=file)=>{const logical=join(root,file);mkdirSync(dirname(logical),{recursive:true});writeFileSync(logical,value);};
   for(const file of sourceRows)write(file);
   if(row.remove)rmSync(join(root,row.remove));
   if(row.write)write(row.write,row.value);
   if(row.directory)mkdirSync(join(root,row.directory));
   if(row.symlink)symlinkSync(join(root,"other.txt"),join(root,row.symlink),"file");
   const result=await exact.physicalExtent({base,lane,release},selected,row.wrongDigest?"sha256:"+hash("different"):sqlDigest,new AbortController().signal);
   assert.equal(Boolean(result),row.want,row.name);
   if(result)assert.equal(result.sourceDigest,sqlDigest,row.name);
  }
 }finally{exact.close();}
 const selection={version:1,entries:[{path:"M",kind:"directory",required:true}]};
 const pinned=snapshotHoldCutV1(path);
 try{
  const c=new AbortController(),reason=Error("cancel fixture");c.abort(reason);
  await assert.rejects(pinned.extent({base,lane,release},selection,c.signal),error=>error===reason);
  await assert.rejects(pinned.extent({base,lane:"other",release},selection,new AbortController().signal));
  renameSync(path,path+".old");
  writeFileSync(path,'{"version":1,"open":false,"entries":{}}');
  await assert.rejects(pinned.extent({base,lane,release},selection,new AbortController().signal));
 }finally{pinned.close();}
 const released=snapshotHoldCutV1(path);
 try{
  release();
  await assert.rejects(released.extent({base,lane,release},selection,new AbortController().signal));
 }finally{released.close();}
 console.log(JSON.stringify({membership:fixture.cases.length,custody:4,physical:fixture.physical.length}));
}finally{release();db.close();rmSync(scratch,{recursive:true,force:true});}
