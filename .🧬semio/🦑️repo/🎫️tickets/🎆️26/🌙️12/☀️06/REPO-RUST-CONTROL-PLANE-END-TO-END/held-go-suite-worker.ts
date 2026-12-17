import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,realpathSync,rmSync,writeFileSync,chmodSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import Ajv from "ajv";
import {
 checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,withExistingCheckoutExtentV1,requireCheckoutExtentV1,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {
 createIssuedResourceControlV1,createScriptProcessEnvelope,scriptResourceProcessEnvironmentV1,withScriptProcessEnvelope,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/🐹️go/🪆️suite-port/🔣️.json" with {type:"json"};
import {issueSnapshotGoGrantV1,readSnapshotGoGrantV1,snapshotGoGrantSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️go-grant/🟦️.ts";
import {snapshotHoldCutV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts";
import {snapshotLeaseTakeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
import assert from "node:assert/strict";
import fixture from "./held-go-suite-worker.json" with {type:"json"};

const bind=schema.definitions.Worker.const,policy=checkoutSnapshotProtocolV1(),layout=fixture.layout;
const toHash=(value:string)=>createHash("sha256").update(value).digest("hex");
const binary=realpathSync(process.argv[2]!),base=realpathSync(process.argv[3]!);
const work=join(base,"live"),owner=bind.module.split("/").slice(0,-2).join("/"),cases=owner+"/🧪️tests";
const expectedRow=(source:string,test:boolean)=>[bind.module+"/zz_semio_"+toHash(posix.relative(bind.module,source)).slice(0,16)+(test?"_test":"")+".go",source];
const expectedSources=fixture.sourceRows,expectedTests=[expectedRow(cases+"/one/🐹️.go",true)];
const old=process.env.SEMIO_LAND_CACHE,volume=process.env.SEMIO_LAND_OVERLAY_VOLUME;
process.env.SEMIO_LAND_CACHE=base;
process.env.SEMIO_LAND_OVERLAY_VOLUME="off";
mkdirSync(work);

function setup(label:string,manifest:string){
 const inputs=new Map<string,string>([
  [bind.module+"/go.mod",manifest],
  [bind.module+"/plain.go",fixture.production],
  [bind.module+"/🐹️.go",fixture.production],
  [cases+"/one/🐹️.go",fixture.ownerCase],
  ["go.work","go 1.25\n\nuse (\n\t./"+bind.module+"\n)\n"],
 ]);
 const ledger=[...inputs].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(([file,text])=>"f\t"+file+"\t"+toHash(text)+"\t-\n").join("");
 const digest=toHash(ledger),root=join(checkoutSnapshotBaseV1(work),checkoutSnapshotIdV1(digest));
 mkdirSync(root,{recursive:true});
 for(const [name,text] of inputs){
  const path=join(root,...name.split("/"));
  assert.ok(path.length<=256,"fixture path exceeds budget");
  mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);
  if(process.platform!=="win32")chmodSync(path,0o444);
 }
 writeFileSync(join(root,policy.rowsName),ledger);
 writeFileSync(join(root,policy.receiptName),JSON.stringify({version:1,origin:work,digest,files:inputs.size,links:0,bytes:0}));
 return {label,root,digest};
}

const records=[
 setup("canonical",bind.moduleDirective+"\n\ngo 1.25\n"),
 setup("replacement",bind.moduleDirective+"\n\ngo 1.25\nreplace example.test/outside => ../outside\n"),
];
const shape=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Reply"});
const found:Record<string,string|string[]|number>={};
try{
 for(const {label,root,digest} of records){
  const call=["repo","run",bind.task,"--exclude-dependencies"];
  const issued=createScriptProcessEnvelope({version:1,owner:"go-suite-subprocess-law",maximumElapsedMilliseconds:10000},{
   workspaceRoot:root,codeRoot:root,originalRoot:work,tool:"semio",arguments:call,selection:call,launches:[call],
  },Date.now());
  await withScriptProcessEnvelope(issued,async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"go suite worker",4000);
   const answer=await withExistingCheckoutExtentV1(work,root,digest,{version:1,entries:[
    {path:bind.module,kind:"directory",required:true},
    {path:cases,kind:"directory",required:true},
    {path:"go.work",kind:"file",required:true},
   ]},control.signal,async extent=>{
    const checked=await requireCheckoutExtentV1(extent);
    const layoutDigest=toHash(JSON.stringify(Object.fromEntries(Object.entries(layout).sort(([a],[b])=>a<b?-1:Number(a>b)))));
    const binding={holder:checked.holder,task:bind.task,module:bind.module,sourceDigest:checked.digest,layoutDigest};
    const environment=scriptResourceProcessEnvironmentV1(control,{[bind.environment]:binary});
    const invoke=async(override:Partial<typeof binding>,env=environment)=>{
     const input=JSON.stringify({version:1,operation:"go-suite",binding:{...binding,...override},layout});
     const child=Bun.spawn([binary,bind.argument],{cwd:root,env,stdin:new Blob([input]),stdout:"pipe",stderr:"pipe"});
     const [status,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
     assert.equal(stderr,"");
     return {status,stdout};
    };
    const accepted=await invoke({});
    if(label==="replacement"){
     assert.deepEqual(accepted,{status:bind.unavailable,stdout:""});
     found.replacement=accepted.status;
     return true;
    }
    assert.equal(accepted.status,0);
    const reply=JSON.parse(accepted.stdout);
    assert.ok(shape(reply),JSON.stringify(shape.errors));
    assert.deepEqual(reply.binding,binding);
    assert.deepEqual(reply.packages,fixture.packages);
    assert.deepEqual(reply.sourceReplacements,expectedSources);
    assert.deepEqual(reply.testReplacements,expectedTests);
    assert.equal(reply.testReplacements.length,fixture.testRows);
    const fake=checked.holder.split("-")[0]+"-"+"0".repeat(32);
    assert.deepEqual(await invoke({holder:fake}),{status:bind.unavailable,stdout:""});
    assert.deepEqual(await invoke({},{}),{status:bind.unavailable,stdout:""});
    const waiting=Bun.spawn([binary,bind.argument],{cwd:root,env:{...environment,SEMIO_GO_SUITE_TEST_READY:"1"},stdin:"pipe",stdout:"pipe",stderr:"pipe"});
    const progress=waiting.stderr.getReader();
    const ready=await progress.read();
    assert.equal(new TextDecoder().decode(ready.value).trim(),"Go suite observing cancellation");
    waiting.kill("SIGTERM");
    waiting.stdin.end();
    const cancelled=await waiting.exited;
    assert.equal(cancelled,bind.cancelled);
    assert.equal(await new Response(waiting.stdout).text(),"");
    progress.releaseLock();
    found.cancelled=cancelled;
    found.packages=reply.packages;
    found.testRows=reply.testReplacements.length;
    return true;
   });
   assert.equal(answer,true,label);
  });
 }
 const call=["repo","run",bind.task,"--exclude-dependencies"],selected=snapshotGoGrantSelectionV1(call);
 assert.ok(selected);
 const lane="go",store=join(base,"s"),root=join(store,lane),manifestPath=join(store,lane+".manifest.json"),receipt=join(store,lane+".receipt.json");
 mkdirSync(root,{recursive:true});
 const taxonomy={testsDirName:layout.testsDirectory,testFixturesDirName:layout.opaqueDirectoryNames[0],testOraclesDirName:layout.opaqueDirectoryNames[1],
  packagesDirName:layout.packagesDirectory,testAdapterFileKinds:{[layout.languageDirectory]:"go-source"},
  fileKinds:{"go-source":{emoji:"🐹️",extensionChains:[".go"]}},
  semanticDirectoryMemberKinds:{"members-of-members-of-members-of-modules":{memberNames:layout.sourceDirectoryNames}}};
 const manifest=bind.moduleDirective+"\n\ngo 1.25\n",inputs=new Map<string,string>([
  [bind.module+"/go.mod",manifest],[bind.module+"/plain.go",fixture.production],[bind.module+"/🐹️.go",fixture.production],
  [cases+"/one/🐹️.go",fixture.ownerCase],["go.work","go 1.25\n\nuse (\n\t./"+bind.module+"\n)\n"],
  ["📋️project.json",JSON.stringify({metadata:{semio:{taxonomy:bind.taxonomy}}})],[bind.taxonomy,JSON.stringify(taxonomy)],
 ]);
 for(const [name,text] of inputs){
  const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);
 }
 const rows=[...inputs].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
 const sourceDigest="sha256:"+toHash(rows.map(([path,text])=>path+"\0"+toHash(text)+"\n").join(""));
 const closed=JSON.stringify({version:1,open:false,entries:Object.fromEntries(rows.map(([path,text])=>[path,["0:0:1:-:",toHash(text)]]))});
 writeFileSync(manifestPath,closed);writeFileSync(receipt,JSON.stringify({version:1,mode:"root",liveRoot:work,snapshotRoot:root,digest:sourceDigest}));
 const release=await snapshotLeaseTakeV1(store,lane,".lock");assert.ok(release);
 const held=snapshotHoldCutV1(manifestPath);
 try{
  const probeAdapter=process.env.SEMIO_GO_ADAPTER_PROBE==="1";
  const {snapshotViewEnvironmentV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs");
  const view=snapshotViewEnvironmentV1({digest:sourceDigest,liveRoot:work,snapshotRoot:root,receiptFile:receipt},{SEMIO_LANGUAGE:"en"});
  const caller=probeAdapter?(await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts")).createNativeBuildCallerCapabilitiesV1(root,call.slice(1),"semio",view):{
   workspaceRoot:root,codeRoot:root,sourceRoot:root,originalRoot:work,tool:"semio",arguments:call,selection:call,launches:[call],
  };
  const issued=createScriptProcessEnvelope({version:1,owner:"go-suite-build-lane-law",maximumElapsedMilliseconds:10000},caller,Date.now());
  await withScriptProcessEnvelope(issued,async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"go suite build worker",5000);
   const grant=await issueSnapshotGoGrantV1({base:store,lane,release,receipt,held,selection:selected,sourceDigest,origin:work,signal:control.signal});
   assert.ok(grant);
   const readBack=readSnapshotGoGrantV1(root,work,sourceDigest,grant.holder,call,control.signal);
   assert.ok(readBack);assert.equal(await readBack.verify(),true);
   if(probeAdapter){
    const {withNativeLauncherGoSuiteV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🚏️suite/🟦️.ts");
    const environment={...view,[bind.environment]:binary,SEMIO_TOOL_REPO:binary,SEMIO_SOURCE_SNAPSHOT_DIGEST:"0".repeat(64),SEMIO_GO_SUITE_BUILD_LANE_GRANT:grant.holder};
    const before=Object.fromEntries(Object.keys(environment).map(key=>[key,process.env[key]])),cwd=process.cwd();
    try{
     Object.assign(process.env,environment);process.chdir(join(root,bind.module));
     assert.equal(await withNativeLauncherGoSuiteV1(root,process.cwd(),[],invocation,control,{},async plan=>{
      assert.deepEqual(plan.packages,fixture.packages);
      assert.equal(Object.keys(plan.testReplacements).length,fixture.testRows);
     }),true);
     found.adapter="native";
    }finally{
     process.chdir(cwd);
     for(const [key,value] of Object.entries(before))if(value===undefined)delete process.env[key];else process.env[key]=value;
    }
   }
   const layoutDigest=toHash(JSON.stringify(Object.fromEntries(Object.entries(layout).sort(([a],[b])=>a<b?-1:Number(a>b)))));
   for(const row of fixture.buildCases){
    const previous=join(root,bind.module,"plain.go"),extra=join(root,bind.module,"extra.go");
    if(row.change==="write")writeFileSync(previous,"changed");
    if(row.change==="extra")writeFileSync(extra,fixture.production);
    if(row.change==="manifest")writeFileSync(manifestPath,closed+" ");
    if(row.change==="revoke")grant.close();
    try{
     const binding={holder:row.token?"0".repeat(32):grant.holder,task:bind.task,module:bind.module,sourceDigest,layoutDigest};
     const input=JSON.stringify({version:1,operation:"go-suite",binding,layout});
     const environment=scriptResourceProcessEnvironmentV1(control,{[bind.environment]:binary});
     const child=Bun.spawn([binary,bind.argument],{cwd:root,env:environment,stdin:new Blob([input]),stdout:"pipe",stderr:"pipe"});
     const [status,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
     assert.equal(stderr,"",row.name);
     assert.equal(status,row.expect,row.name);
     if(status===0){
      const response=JSON.parse(stdout);assert.ok(shape(response),JSON.stringify(shape.errors));
      assert.deepEqual(response.binding,binding);
      assert.deepEqual(response.packages,fixture.packages);
      assert.deepEqual(response.sourceReplacements,expectedSources);
      assert.deepEqual(response.testReplacements,expectedTests);
     }else{
      assert.equal(stdout,"",row.name);
      if(row.change==="write"||row.change==="extra")assert.equal(await readBack.verify(),false,row.name);
      if(row.change==="revoke")await assert.rejects(readBack.verify(),/grant changed/u);
     }
    }finally{
     if(row.change==="write")writeFileSync(previous,fixture.production);
     if(row.change==="extra")rmSync(extra);
     if(row.change==="manifest")writeFileSync(manifestPath,closed);
    }
   }
   found.buildLane=fixture.buildCases.length;
  });
 }finally{held.close();release();}
 console.log(JSON.stringify(found));
}finally{
 for(const {root} of records)if(existsSync(root))rmSync(root,{force:true,recursive:true});
 if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;
 if(volume===undefined)delete process.env.SEMIO_LAND_OVERLAY_VOLUME;else process.env.SEMIO_LAND_OVERLAY_VOLUME=volume;
}
