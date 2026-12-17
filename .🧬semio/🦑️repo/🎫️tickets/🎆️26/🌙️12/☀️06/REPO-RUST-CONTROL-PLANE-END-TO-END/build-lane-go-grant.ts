import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./build-lane-go-grant.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️go-grant/🔣️.json" with {type:"json"};
import {issueSnapshotGoGrantV1,snapshotGoGrantEnvironmentV1,snapshotGoGrantSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️go-grant/🟦️.ts";
import {snapshotRunV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {snapshotHoldCutV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts";
import {snapshotLeaseTakeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const db=new Database(":memory:"),oracle=db.query("select json_extract(?1,'$.mode') = 'root' and json_extract(?1,'$.origin') = ?2 and json_extract(?1,'$.lease') = ?3 and json_extract(?1,'$.physical') = 1 and json_extract(?1,'$.content') = 1 as accepted");
const validate=new Ajv().compile(schema);
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
const scratch=mkdtempSync(join(realpathSync(process.argv[2]!),"bg-"));
try {
 for(const [index,row] of fixture.cases.entries()){
  const base=join(scratch,String(index),"s"),lane="main",root=join(base,lane),origin=join(scratch,"live"),manifest=join(base,lane+".manifest.json"),receiptFile=join(base,lane+".receipt.json");
  mkdirSync(root,{recursive:true});mkdirSync(origin,{recursive:true});
  const release=await snapshotLeaseTakeV1(base,lane,".lock");assert.ok(release);
  const foreign=await snapshotLeaseTakeV1(base,"other",".lock");assert.ok(foreign);
  const source="main.go",input="package main\n",sourceDigest="sha256:"+hash(source+"\0"+hash(input)+"\n");
  writeFileSync(join(root,source),row.changedBytes?input+"// changed":input);
  writeFileSync(manifest,JSON.stringify({version:1,open:false,entries:{[source]:["0:0:1:-:",hash(input)]}}));
  const liveRoot=row.wrongOrigin?root:origin,mode=row.wrongMode?"digest":"root",receipt={version:1,mode,liveRoot,snapshotRoot:root,digest:sourceDigest};
  writeFileSync(row.receiptLink?receiptFile+".source":receiptFile,JSON.stringify(receipt));
  if(row.receiptLink)symlinkSync(receiptFile+".source",receiptFile,"file");
  const held=snapshotHoldCutV1(manifest);
  try {
   if(row.releaseFirst)release();
   if(row.replaceLock){const lock=join(base,lane+".lock");renameSync(lock,lock+".old");cpSync(lock+".old",lock,{recursive:true});}
   const selection={version:1,entries:[{path:source,kind:"file",required:true}]};
   const observed=await issueSnapshotGoGrantV1({base,lane,release:row.foreignRelease?foreign:release,receipt:receiptFile,held,selection,sourceDigest,origin,signal:new AbortController().signal}).catch(()=>undefined);
   const independent=oracle.get(JSON.stringify({mode,origin:liveRoot,lease:row.releaseFirst||row.foreignRelease||row.replaceLock?"other":lane,physical:!row.receiptLink,content:!row.changedBytes}),origin,lane) as {accepted:number};
   assert.equal(Boolean(independent.accepted),row.issued,row.name);
   assert.equal(Boolean(observed),row.issued,row.name);
   if(observed){
    assert.equal(existsSync(observed.path),row.retained);
    const value=JSON.parse(readFileSync(observed.path,"utf8"));
    assert.equal(validate(value),true,JSON.stringify(validate.errors));
    assert.equal(value.sourceDigest,sourceDigest);
    assert.equal(value.holder,observed.holder);
    observed.close();
    assert.equal(existsSync(observed.path),false);
    observed.close();
   }
  }finally{held.close();release();foreign();}
 }
 const task="@semio-tech/repo-launcher-go:test",expected=["repo","run",task,"--exclude-dependencies"],selection=snapshotGoGrantSelectionV1(expected);
 assert.ok(selection);
 for(const [index,row] of fixture.routes.entries()){
  const directory=join(scratch,"route",String(index)),root=join(directory,"live"),base=join(directory,"s"),probe=join(directory,"observed.json"),entry=join(root,"door.mjs"),lane="launcher";
  for(const item of selection.entries){
   if(!item.required||row.omitWork&&item.path==="go.work")continue;
   const file=join(root,item.path,item.kind==="directory"?"go.mod":"");
   mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"source "+item.path+"\n");
  }
  writeFileSync(entry,"import {existsSync,readFileSync,writeFileSync} from \"node:fs\";\nimport {basename,dirname,join} from \"node:path\";\nconst env=process.env,root=env.SEMIO_WORKSPACE_ROOT,base=dirname(root),lane=basename(root);\nconst holder=env.SEMIO_GO_SUITE_BUILD_LANE_GRANT,lock=join(base,lane+\".lock\"),path=holder&&join(lock,\"go-suite-\"+holder+\".json\");\nconst value=path&&JSON.parse(readFileSync(path,\"utf8\"));\nwriteFileSync(env.PROBE,JSON.stringify({holder,value,args:process.argv.slice(2),lock,held:existsSync(lock),marker:env.SEMIO_SOURCE_SNAPSHOT}));\n");
  const arguments_=["repo","run",task,row.option],environment={SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_MODE:"on",PROBE:probe,[snapshotGoGrantEnvironmentV1]:"outside"};
  const result=await snapshotRunV1({root,entry,cwd:root,operation:arguments_.slice(1),arguments:arguments_,mode:"root",environment,lane,required:true},
   {base,repoCommand:[process.execPath],heavyMembers:[],link:async()=>{},admit:async()=>{},sleep:async()=>{},notice:()=>{}});
  assert.equal(result.kind,"spawned",row.name);
  if(result.kind!=="spawned")throw Error(row.name);
  assert.equal(result.code,0,row.name);
  const observed=JSON.parse(readFileSync(probe,"utf8"));
  assert.equal(observed.held,true,row.name);
  assert.deepEqual(observed.args,arguments_,row.name);
  assert.equal(Boolean(observed.holder),row.issued,row.name);
  if(observed.value){
   assert.equal(validate(observed.value),true,JSON.stringify(validate.errors));
   assert.equal(observed.value.sourceDigest,result.receipt.digest,row.name);
   assert.equal(observed.marker,result.receipt.digest,row.name);
   assert.equal(observed.value.owner.pid,process.pid,row.name);
  }
  assert.equal(existsSync(observed.lock),false,row.name);
 }
 console.log(JSON.stringify({issuedGoGrants:fixture.cases.length,snapshotRoutes:fixture.routes.length}));
}finally{db.close();rmSync(scratch,{recursive:true,force:true});}
