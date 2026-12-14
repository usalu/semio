import ts from "typescript";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync as text} from "node:fs";
import {copyFile,lstat,mkdir,mkdtemp,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join,relative,resolve} from "node:path";
const workspace=process.cwd();
const ticket=import.meta.dir, generated=join(ticket,"🗑️generated"),stage=join(generated,"bim-native-held-contract-2206");
const digest=bytes=>createHash("sha256").update(bytes).digest("hex");
const manifest=text(join(stage,"manifest.json"));
assert.equal(digest(manifest),"31b4c9e11a9abe2a6352889186a79072845f4857beb0c406ed78aa81c621f844");
const [[publicationPath,,], [rendererPath,,], [launcherPath,,]]=JSON.parse(manifest);
const [publication,renderer,launcher]=JSON.parse(manifest).map(([p,b,a])=>{
 assert.equal(digest(text(join(workspace,p))),b);
 const after=text(join(stage,"objects",a),"utf8");assert.equal(digest(after),a);
 return ts.createSourceFile(p,after,ts.ScriptTarget.Latest,true);
});
function compile(source,name,ports) {
 assert.equal(source.parseDiagnostics.length,0);
 const node=source.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text===name);
 assert.ok(node,name);
 const tsSource=node.getText(source).replace(/^export /,"");
 const js=ts.transpileModule(tsSource,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None},reportDiagnostics:true});
 assert.deepEqual(js.diagnostics,[]);
 return new Function(...Object.keys(ports),js.outputText+";return "+name)(...Object.values(ports));
}
const launch=launcher.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="nativeRendererContractIdentityV1");
assert.ok(launch.getText(launcher).includes("return await readPublishedNativeRendererContractV1("));
assert.ok(!launch.getText(launcher).includes("async path => recorded(path)"));
const os="🧰️framework/🛍️products/💻️os/🔨️modules/";
const contractRoot=join(workspace,os,"🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract");
const {readHostGuestContractIdentityV1:readContract,HOST_GUEST_CONTRACT_RECORD_FILE:record}=await import(join(contractRoot,"🟦️.ts"));
const schema=JSON.parse(text(join(contractRoot,"🧬️schema/🔣️.json"))).$defs.HostGuestContractIdentityV1.const.schema;
const vectors=JSON.parse(text(join(ticket,"native-held-contract-2206.vectors.json")));
const cases=[];
for(const vector of vectors.cases){
 const root=await mkdtemp(join(generated,"nc-")),storeRoot=join(root,"s"),published=join(storeRoot,"pub");
 const owner="model/Cargo.toml", executable=process.platform==="win32"?"semio-wgpu-native.exe":"semio-wgpu-native";
 const events=[];let held;
 const control={signal:new AbortController().signal};
 try {
  await mkdir(published,{recursive:true});
  await writeFile(join(published,executable),"real publication fixture",{mode:0o700});
  const files=[executable];
  if(vector.record!==null){
   files.push(record);
   const canonical=JSON.stringify({schema,digest:vector.record})+"\n";
   await writeFile(join(published,record),vector.canonical?canonical:canonical+" ");
  }
  await writeFile(join(published,".semio-artifact.json"),JSON.stringify({version:1,files,owner}));
  const ports={
   resolve,relative,join,dirname,basename,createHash,lstat,readFile,readdir,
   withRepositoryCompilerStoreV1:async (_root,_mode,c,_env,body)=>body({root:storeRoot,storage:{allocation:{bytes:1048576},recheck:async()=>{}},environment:{}},c),
   withResourceLeases:async({resources},body)=>{assert.equal(held,undefined);held=resources[0].resource;events.push(held==="artifact:"+published?"publication":"pin");try{return await body();}finally{held=undefined;}},
   withRequestedIssuedResourceControlV1:async(c,_req,body)=>body(c),
   stageExecutableDigestV1:async(dir,_owner,source)=>{assert.equal(held,"artifact:"+published);await mkdir(dir,{recursive:true});await copyFile(source,join(dir,basename(source)));},
   requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},scriptInvocationEnvironment:()=>({}),machinePathV1:join,
   requireNativeStoragePathV1:(_root,file)=>file,publishedCargoArtifactDirectoryV1:()=>published,requirePublishedCargoArtifactPresentV1:async()=>{},
   machOSignatureDefectV1:async()=>undefined,publishedExecutableDigestV1:async path=>digest(await readFile(path)),retireArtifactDirectoriesV1:async()=>{},
   publishedCargoExecutionEnvironmentV1:()=>({})
  };
  const consumer=compile(publication,"withRepositoryPublishedCargoExecutableV1",ports);
  const old=ts.createSourceFile(publicationPath,text(join(workspace,publicationPath),"utf8"),ts.ScriptTarget.Latest,true);
  const existing=compile(old,"withRepositoryPublishedCargoExecutableV1",ports);
  const legacy=await existing(join(root,owner),executable,root,"prototype",{},control,async artifact=>(await readContract(dirname(artifact.path)))?.digest??null);
  assert.equal(legacy,null);
  events.length=0;
  const reader=compile(renderer,"readPublishedNativeRendererContractV1",{process,join,withRepositoryPublishedCargoExecutableV1:consumer,
   readHostGuestContractIdentityV1:async dir=>{assert.equal(held,"artifact:"+published);assert.equal(dir,published);events.push("read");return readContract(dir);}
  });
  assert.deepEqual(await reader(join(root,"model"),"prototype",root,{},control),{digest:vector.expected});
  assert.deepEqual(events,["publication","read","pin"]);
  cases.push(vector.name);
 } finally {await rm(root,{recursive:true,force:true});}
}
console.log(JSON.stringify({cases,guarded:3,fixtureIO:"physical",production:"extracted functions"}));
