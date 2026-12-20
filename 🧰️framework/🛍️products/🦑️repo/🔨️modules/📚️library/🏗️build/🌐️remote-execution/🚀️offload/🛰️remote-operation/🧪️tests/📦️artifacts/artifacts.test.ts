/** 📦️ Contract: the `.wasm` files a build report names equal an independent Python oracle; a worker puts them into the content store under their digests and the requester reads them back only when size and sha256 hold, never outside its output folder, never more than the policy bounds.
 * @see ../../📦️artifacts/🟦️.ts */
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import type{RemoteExecutionContentV1}from"../../../../🗄️content/🟦️.ts";
import{cargoPackageNameV1,cargoWasmArtifactsV1,fetchRemoteArtifactsV1,putRemoteArtifactsV1,remoteArtifactsProblemV1}from"../../📦️artifacts/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationProblemV1}from"../../📐️policy/🟦️.ts";
import vectors from"./artifacts.json"with{type:"json"};

const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const store=()=>{const blobs=new Map<string,Uint8Array>();const content={write:async(_i:string,digest:{hash:string},source:Uint8Array)=>{blobs.set(digest.hash,source);},read:async(_i:string,digest:{hash:string})=>blobs.get(digest.hash)} as unknown as RemoteExecutionContentV1;return{blobs,content};};

test("the files of every case equal the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./artifacts.py",import.meta.url)),fileURLToPath(new URL("./artifacts.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const rows=JSON.parse(done.stdout) as {name:string;files:{source:string;path:string}[]}[];
 expect(rows.length).toBe(vectors.cases.length);
 for(const [at,row] of rows.entries()){const item=vectors.cases[at]!;expect(cargoWasmArtifactsV1(item.lines.join("\n"),item.packages,item.target,item.configuration),item.name).toEqual(row.files);}
 expect(rows.some(row=>row.files.length===0)&&rows.some(row=>row.files.length>0)).toBe(true);
});

test("the package of an id is read in the three forms",()=>{
 expect(cargoPackageNameV1("path+file:///r/a#semio-a@0.1.0")).toBe("semio-a");
 expect(cargoPackageNameV1("path+file:///r/semio-b#0.1.0")).toBe("semio-b");
 expect(cargoPackageNameV1("semio-c 0.1.0 (path+file:///r/c)")).toBe("semio-c");
});

test("a worker puts the files under their digests and the requester writes them verified and atomically",async()=>{
 const staging=mkdtempSync(join(tmpdir(),"semio-artifacts-")),output=join(staging,"out");
 try{
  const one=new TextEncoder().encode("\0asm one"),two=new Uint8Array(0);
  writeFileSync(join(staging,"a.wasm"),one);writeFileSync(join(staging,"b.wasm"),two);
  const {content,blobs}=store(),artifacts=await putRemoteArtifactsV1({files:[{source:join(staging,"a.wasm"),path:"wasm32-wasip2/release/a.wasm"},{source:join(staging,"b.wasm"),path:"wasm32-wasip2/release/b.wasm"}],content,instance:"i"});
  expect(artifacts).toEqual([{path:"wasm32-wasip2/release/a.wasm",sha256:sha(one),bytes:one.length},{path:"wasm32-wasip2/release/b.wasm",sha256:sha(two),bytes:0}]);
  expect(blobs.has(sha(one))).toBe(true);
  expect(remoteOperationProblemV1("Result",{version:1,kind:"operation",origin:"w",operation:"cargo build",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},artifacts})).toBeUndefined();
  const written=await fetchRemoteArtifactsV1({artifacts,content,instance:"i",output});
  expect(written.length).toBe(2);
  expect(readFileSync(join(output,"wasm32-wasip2","release","a.wasm"))).toEqual(Buffer.from(one));
  expect(existsSync(join(output,"wasm32-wasip2","release","b.wasm"))).toBe(true);
 }finally{rmSync(staging,{recursive:true,force:true});}
});

test("a blob that differs from its digest or size, a missing blob, an unsafe path and an oversized set are refused",async()=>{
 const staging=mkdtempSync(join(tmpdir(),"semio-artifacts-"));
 try{
  const good=new TextEncoder().encode("good"),{content,blobs}=store(),row={path:"t/c/a.wasm",sha256:sha(good),bytes:good.length};
  blobs.set(row.sha256,new TextEncoder().encode("evil"));
  await expect(fetchRemoteArtifactsV1({artifacts:[row],content,instance:"i",output:join(staging,"o")})).rejects.toThrow("digest");
  expect(existsSync(join(staging,"o","t","c","a.wasm"))).toBe(false);
  blobs.delete(row.sha256);
  await expect(fetchRemoteArtifactsV1({artifacts:[row],content,instance:"i",output:join(staging,"o")})).rejects.toThrow("digest");
  for(const path of["../x.wasm","/abs.wasm","a//b.wasm","a/../b.wasm","a\\b.wasm",""])expect(remoteArtifactsProblemV1([{...row,path}]),path).toBeDefined();
  expect(remoteArtifactsProblemV1([row,row])).toContain("repeated");
  expect(remoteArtifactsProblemV1([{...row,sha256:"zz"}])).toContain("digest");
  expect(remoteArtifactsProblemV1([{...row,bytes:policy.limits.maximumArtifactBytes+1}])).toContain("bytes");
  expect(remoteArtifactsProblemV1(Array.from({length:policy.limits.maximumArtifactFiles+1},(_,at)=>({...row,path:`t/c/${at}.wasm`})))).toContain("files");
  writeFileSync(join(staging,"a.wasm"),good);
  await expect(putRemoteArtifactsV1({files:[{source:join(staging,"a.wasm"),path:"t/c/a.wasm"}],content,instance:"i",read:()=>new TextEncoder().encode("changed!")})).rejects.toThrow("changed");
  await expect(putRemoteArtifactsV1({files:[{source:join(staging,"missing.wasm"),path:"t/c/m.wasm"}],content,instance:"i"})).rejects.toThrow();
 }finally{rmSync(staging,{recursive:true,force:true});}
});
