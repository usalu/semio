import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmod,mkdir,mkdtemp,readFile,rm,stat,symlink,unlink,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const framework="🧰️framework/🔨️modules",checkout=framework+"/🏃️process/🏗️build/📸️checkout-snapshot";
const observation="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔬️observation";
const ticket=dirname(fileURLToPath(import.meta.url));
const workspace=process.env.SEMIO_PROOF_SOURCE??resolve(ticket,"../../../../../../..");
const load=(path:string)=>import(pathToFileURL(join(workspace,path)).href);
const {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1,checkoutSnapshotProtocolV1}=await load(checkout+"/🟦️.ts");
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load(framework+"/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1:worker}=await load(observation+"/🟦️.ts");
const {stageFrozenRepoReleaseV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts");
const {files,cases}=JSON.parse(await readFile(join(workspace,checkout,"🧪️tests/verify-modes.json"),"utf8"));
const binary=resolve(process.argv[2]!),prior=process.argv[3]&&resolve(process.argv[3]);
const scratch=await mkdtemp(join(ticket,"🗑️generated","m-")),root=join(scratch,"w"),state=join(scratch,"s");
try{
 await mkdir(root);
 for(const file of files){await writeFile(join(root,file.name),file.text);await chmod(join(root,file.name),file.mode);}
 const cut=await captureCheckoutSnapshotV1({workspace:root,state,entries:files.map(file=>file.name),readOnly:false,retention:{minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"}});
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:snapshot-mode-process",maximumElapsedMilliseconds:15000},{},Date.now());
 await withScriptProcessEnvelope(envelope,async original=>{
  const control=createIssuedResourceControlV1(original,"test:snapshot-mode-process",12000);
  const observe=await selectNativeSourceFileReaderV1(binary,original,control,cut.root,control.signal);
  assert.ok(observe);
  if(prior)assert.equal(await selectNativeSourceFileReaderV1(prior,original,control,cut.root,control.signal),undefined);
  const name=process.platform==="win32"?"repo.exe":"repo",published=join(scratch,"published"),source=join(scratch,name);
  const bytes=Buffer.from("release artifact fixture"),sha256=createHash("sha256").update(bytes).digest("hex");
  await writeFile(source,bytes,{mode:0o755});
  const facts={version:1,source:cut.digest,lock:sha256,configuration:sha256,toolchain:sha256,toolchainIdentity:sha256,recipe:sha256,plan:sha256,observation:sha256,binary:{name,sha256,bytes:bytes.length}};
  const stage={cut,facts,source,destination:published,owner:"test:release-modes",leaseDirectory:join(scratch,"leases"),control};
  await stageFrozenRepoReleaseV1(stage);
  const publishedReceipt=await readFile(join(published,"release-source.json"));
  for(const row of cases){
   for(const file of files)await chmod(join(cut.root,file.name),file.mode);
   if(row.file)await chmod(join(cut.root,row.file),row.mode);
   const names=files.map(file=>file.name),expected=await Promise.all(names.map(async name=>{
    const path=join(cut.root,name),bytes=await readFile(path),info=await stat(path);
    return {sha256:createHash("sha256").update(bytes).digest("hex"),executable:process.platform!=="win32"&&(info.mode&0o111)!==0};
   }));
   const response=JSON.parse(execFileSync(binary,[worker.argument],{cwd:cut.root,input:JSON.stringify({version:2,paths:names}),encoding:"utf8"}));
   assert.deepEqual(response,{version:2,files:expected});
   let observed=0;
   const fileObserver={maximumFiles:worker.maximumFiles,read:async(paths:readonly string[],signal:AbortSignal)=>{
    const result=await observe(cut.root,paths,signal);
    observed+=result?.filter(row=>row!==null).length??0;
    return result;
   }};
   const start=performance.now(),fallback=await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true}),fallbackMs=performance.now()-start;
   const nativeStart=performance.now(),native=await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true,fileObserver}),nativeMs=performance.now()-nativeStart;
   const changed=process.platform==="win32"?[]:row.changed;
   assert.deepEqual(native,fallback);
   assert.deepEqual(fallback,{ok:changed.length===0,digest:cut.digest,changed,extra:[]});
   assert.equal(observed,names.length);
   if(changed.length){
    await assert.rejects(stageFrozenRepoReleaseV1(stage),/Frozen release source changed/);
    assert.deepEqual(await readFile(join(published,name)),bytes);
    assert.deepEqual(await readFile(join(published,"release-source.json")),publishedReceipt);
   }
   console.log(JSON.stringify({name:row.name,observed,changed,fallbackMs,nativeMs}));
  }
  const path=join(cut.root,"plain.txt"),rowsPath=join(cut.root,checkoutSnapshotProtocolV1().rowsName);
  await chmod(path,0o644);
  const rows=await readFile(rowsPath,"utf8");
  await chmod(rowsPath,0o644);
  for(const [text,pattern] of [[rows+rows.split("\n")[0]+"\n",/Unambiguous checkout rows/],[rows.replace(/\t[x-]\n/u,"\t?\n"),/Invalid checkout row/]] as const){
   await writeFile(rowsPath,text);
   await assert.rejects(verifyCheckoutSnapshotV1(cut.root),pattern);
  }
  await writeFile(rowsPath,rows);
  await writeFile(path,"different\n");
  assert.deepEqual((await verifyCheckoutSnapshotV1(cut.root)).changed,["plain.txt"]);
  if(process.platform!=="win32"){
   const result=await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true,fileObserver:{maximumFiles:worker.maximumFiles,read:async(paths:readonly string[],signal:AbortSignal)=>{
    await unlink(path);
    await symlink(join(root,"plain.txt"),path);
    return observe(cut.root,paths,signal);
   }}});
   assert.deepEqual(result.changed,["plain.txt"]);
  }
  console.log(JSON.stringify({priorFallback:!!prior,malformedRows:true,byteChange:true,linkReplacement:process.platform!=="win32",publicationRefusedModeChanges:process.platform!=="win32"}));
 });
}finally{await rm(scratch,{recursive:true,force:true});}
