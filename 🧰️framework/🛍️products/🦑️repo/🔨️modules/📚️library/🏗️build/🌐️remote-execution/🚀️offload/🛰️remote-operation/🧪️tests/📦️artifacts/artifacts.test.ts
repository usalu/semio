/** 📦️ Contract: the `.wasm` files a build report names equal an independent Python oracle; a worker puts them into the content store under their digests and the requester reads them back only when size and sha256 hold, never outside its output folder, never more than the policy bounds.
 * @see ../../📦️artifacts/🟦️.ts */
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{RemoteExecutionContentErrorV1,type RemoteExecutionContentV1}from"../../../../🗄️content/🟦️.ts";
import{cargoPackageNameV1,cargoWasmArtifactsV1,fetchRemoteArtifactsV1,putRemoteArtifactsV1,remoteArtifactsProblemV1}from"../../📦️artifacts/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationProblemV1}from"../../📐️policy/🟦️.ts";
import vectors from"./artifacts.json"with{type:"json"};
import{Database}from"bun:sqlite";
import streaming from"./streaming.json"with{type:"json"};

const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const store=()=>{const blobs=new Map<string,Uint8Array>();const content={write:async(_i:string,digest:{hash:string},source:Uint8Array|AsyncIterable<Uint8Array>)=>{const parts:Uint8Array[]=[];if(source instanceof Uint8Array)parts.push(source);else for await(const part of source)parts.push(part);blobs.set(digest.hash,Buffer.concat(parts));},read:async(_i:string,digest:{hash:string})=>blobs.get(digest.hash),stream:async(_i:string,digest:{hash:string})=>{const bytes=blobs.get(digest.hash);return bytes===undefined?undefined:(async function*(){yield bytes;})();}} as unknown as RemoteExecutionContentV1;return{blobs,content};};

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
  const events:{phase:string;bytes:number;total:number}[]=[],{content,blobs}=store(),artifacts=await putRemoteArtifactsV1({files:[{source:join(staging,"a.wasm"),path:"wasm32-wasip2/release/a.wasm"},{source:join(staging,"b.wasm"),path:"wasm32-wasip2/release/b.wasm"}],content,instance:"i",progress:event=>events.push(event)});
  expect(artifacts).toEqual([{path:"wasm32-wasip2/release/a.wasm",sha256:sha(one),bytes:one.length},{path:"wasm32-wasip2/release/b.wasm",sha256:sha(two),bytes:0}]);
  expect(blobs.has(sha(one))).toBe(true);
  expect(remoteOperationProblemV1("Result",{version:1,kind:"operation",origin:"w",operation:"cargo build",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},artifacts})).toBeUndefined();
  const written=await fetchRemoteArtifactsV1({artifacts,content,instance:"i",output,progress:event=>events.push(event)});
  for(const phase of["hash","upload","download"]){const last=events.filter(event=>event.phase===phase).at(-1);expect(last?.bytes).toBe(one.length);expect(last?.total).toBe(one.length);}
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
  const changed={...content,write:async(instance:string,digest:{hash:string;size:number},body:Uint8Array|AsyncIterable<Uint8Array>,signal?:AbortSignal)=>{writeFileSync(join(staging,"a.wasm"),"changed!");await content.write(instance,digest,body,signal);}};
  await expect(putRemoteArtifactsV1({files:[{source:join(staging,"a.wasm"),path:"t/c/a.wasm"}],content:changed,instance:"i"})).rejects.toThrow("changed");
  await expect(putRemoteArtifactsV1({files:[{source:join(staging,"missing.wasm"),path:"t/c/m.wasm"}],content,instance:"i"})).rejects.toThrow();
 }finally{rmSync(staging,{recursive:true,force:true});}
});


test("the retained artifact byte limit agrees with SQLite without allocating the files",()=>{
 const db=new Database(":memory:");try{for(const row of streaming.limits){const oracle=db.query("select sum(value)<=?2 as valid from json_each(?1)").get(JSON.stringify(row.sizes),streaming.maximumBytes) as {valid:number},artifacts=row.sizes.map((bytes,index)=>({path:'t/c/'+index+'.wasm',sha256:'a'.repeat(64),bytes}));expect(Boolean(oracle.valid),row.name).toBe(row.valid);expect(remoteArtifactsProblemV1(artifacts)===undefined,row.name).toBe(row.valid);}}finally{db.close();}
});

test("artifact downloads stream and preserve the previous file on refusal",async()=>{
 const root=mkdtempSync(join(tmpdir(),"artifact-stream-"));
 try{for(const [index,row] of streaming.downloads.entries()){
  const output=join(root,String(index)),target=join(output,"t","c","a.wasm");await import("node:fs/promises").then(fs=>fs.mkdir(join(output,"t","c"),{recursive:true}));writeFileSync(target,"previous");let reads=0;const controller=new AbortController();
  const content={read:async()=>{reads++;throw Error("whole blob read forbidden");},stream:async()=> (async function*(){for(const [part,chunk] of row.chunks.entries()){yield Uint8Array.from(Buffer.from(chunk,"hex"));if(part+1===row.abortAfter)controller.abort();}})()} as unknown as RemoteExecutionContentV1;
  let accepted=true;try{await fetchRemoteArtifactsV1({artifacts:[{path:"t/c/a.wasm",sha256:row.hash,bytes:row.size}],content,instance:"i",output,signal:controller.signal});}catch{accepted=false;}
  expect(accepted,row.name).toBe(row.valid);expect(row.result!==undefined,row.name).toBe(row.valid);expect(reads,row.name).toBe(0);expect(readFileSync(target).toString("hex"),row.name).toBe(row.result??Buffer.from("previous").toString("hex"));
 }}finally{rmSync(root,{recursive:true,force:true});}
});


test("artifact uploads stream and reject same-length mutation",async()=>{
 const root=mkdtempSync(join(tmpdir(),"artifact-upload-"));
 try{for(const [index,row] of streaming.uploads.entries()){
  const source=join(root,String(index));writeFileSync(source,row.original);let streamed=false;const controller=new AbortController();
  const content={write:async(_instance:string,_digest:unknown,body:Uint8Array|AsyncIterable<Uint8Array>)=>{if(row.mutation!==null)writeFileSync(source,row.mutation);if(body instanceof Uint8Array){expect(body.length).toBe(0);return;}streamed=true;for await(const _chunk of body)if(row.abort)controller.abort();}} as unknown as RemoteExecutionContentV1;
  let result:readonly {sha256:string;bytes:number}[]|undefined;try{result=await putRemoteArtifactsV1({files:[{source,path:"t/c/a.wasm"}],content,instance:"i",signal:controller.signal});}catch{}
  expect(result!==undefined,row.name).toBe(row.valid);if(row.original.length>0)expect(streamed,row.name).toBe(true);if(result!==undefined){expect(result[0]!.bytes).toBe(Buffer.byteLength(row.original));expect(result[0]!.sha256).toBe(sha(Buffer.from(row.original)));}
 }}finally{rmSync(root,{recursive:true,force:true});}
});

test("unsafe upload paths are refused before content is written",async()=>{
 let writes=0;const content={write:async()=>{writes++;}} as unknown as RemoteExecutionContentV1;
 await expect(putRemoteArtifactsV1({files:[{source:"missing",path:"../escape.wasm"}],content,instance:"i"})).rejects.toThrow("path");
 expect(writes).toBe(0);
});

test("transient store failures recreate upload and download streams",async()=>{
 const root=mkdtempSync(join(tmpdir(),"artifact-retry-"));
 try{let writes=0,reads=0,blob=Buffer.alloc(0);const content={write:async(_i:string,_d:unknown,body:Uint8Array|AsyncIterable<Uint8Array>)=>{const parts:Uint8Array[]=[];if(body instanceof Uint8Array)parts.push(body);else for await(const part of body)parts.push(part);if(++writes===1)throw new RemoteExecutionContentErrorV1(14,"offline");blob=Buffer.concat(parts);},stream:async()=> (async function*(){if(++reads===1){yield blob.subarray(0,1);throw new RemoteExecutionContentErrorV1(14,"offline");}yield blob;})()} as unknown as RemoteExecutionContentV1;
  const source=join(root,"source");writeFileSync(source,"payload");const rows=await putRemoteArtifactsV1({files:[{source,path:"t/c/a.wasm"}],content,instance:"i"}),files=await fetchRemoteArtifactsV1({artifacts:rows,content,instance:"i",output:join(root,"out")});expect(writes).toBe(2);expect(reads).toBe(2);expect(readFileSync(files[0]!,"utf8")).toBe("payload");
 }finally{rmSync(root,{recursive:true,force:true});}
});
