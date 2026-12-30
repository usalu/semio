import assert from "node:assert/strict";
import {createHash,randomBytes} from "node:crypto";
import {createReadStream,createWriteStream} from "node:fs";
import {pipeline} from "node:stream/promises";
import {lstat,mkdir,mkdtemp,open,readdir,realpath,rename,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join,relative,isAbsolute} from "node:path";

function expected({nonce,origin}) {
  assert.match(nonce,/^[0-9a-f]{32}$/);
  const url=new URL(origin);
  assert.ok(url.protocol==="http:"&&["localhost","127.0.0.1"].includes(url.hostname)&&url.origin===origin);
  return {version:1,nonce,origin,kind:"dwg-visual-round-trip"};
}
export async function createVisualReceipt(generated,origin) {
  await mkdir(generated,{recursive:true});
  const directory=await mkdtemp(join(generated,"visual-"));
  const result={directory,receiptPath:join(directory,"receipt.json"),nonce:randomBytes(16).toString("hex"),origin};
  expected(result);
  return result;
}
export async function writeVisualReceipt(request) {
  await writeFile(request.receiptPath,JSON.stringify(expected(request))+"\n",{flag:"wx",mode:0o600});
}
export async function hasVisualReceipt({receiptPath,nonce,origin,signal}) {
  signal.throwIfAborted();
  const want=expected({nonce,origin});
  let file;
  try { file=await open(receiptPath,"r"); }
  catch(error) { if(error?.code==="ENOENT")return undefined;throw error; }
  let text;
  try {
    const stat=await file.stat();assert.ok(stat.isFile()&&stat.size<=1024,"Bounded visual receipt required");
    const buffer=Buffer.alloc(1025),{bytesRead}=await file.read(buffer,0,buffer.length,0);
    assert.ok(bytesRead<=1024,"Bounded visual receipt required");
    text=buffer.subarray(0,bytesRead).toString("utf8");
  } finally { await file.close(); }
  assert.deepEqual(JSON.parse(text),want,"Matching fresh visual receipt required");
  return true;
}
export async function retainVisualProof(request) {
  const {preview,generated,signal}=request;
  if(!await hasVisualReceipt(request))return undefined;
  const base=await realpath(generated);
  if(request.files!==undefined)return retainCheckedPreview(preview,base,request.files,signal);
  const parent=await realpath(dirname(preview)),local=relative(base,parent);
  assert.ok(local&&!local.startsWith("..")&&!isAbsolute(local)&&basename(preview)==="v","Candidate preview inside generated directory required");
  const info=await lstat(preview);assert.ok(info.isDirectory()&&!info.isSymbolicLink(),"Real candidate preview required");
  signal.throwIfAborted();
  const proof=await mkdtemp(join(base,"proof-")),destination=join(proof,"v");
  let moved=false;
  try {
    await rename(preview,destination);moved=true;
    if(signal.aborted){await rename(destination,preview);moved=false;signal.throwIfAborted();}
    return proof;
  } catch(error) {
    if(!moved)await rm(proof,{recursive:true,force:true});
    throw error;
  }
}

async function retainCheckedPreview(preview,base,files,signal) {
  const expected=previewFiles(files);
  const proof=await mkdtemp(join(base,"proof-")),destination=join(proof,"v");
  try {
    for(const name of expected.keys()) assert.ok(join(destination,name).length<=256,"Path exceeds 256 characters: "+name);
    await mkdir(destination);
    for(const name of expected.keys()) {
      signal.throwIfAborted();
      const target=join(destination,name);
      await mkdir(dirname(target),{recursive:true});
      await pipeline(createReadStream(join(preview,name)),createWriteStream(target,{flags:"wx"}),{signal});
    }
    await assertVerifiedPreview(destination,files,signal);
    signal.throwIfAborted();
    return proof;
  } catch(error) {
    await rm(proof,{recursive:true,force:true});
    throw error;
  }
}

function previewFiles(files) {
  const expected=new Map();
  for(const file of files) {
    assert.ok(typeof file.path==="string"&&file.path.split("/").every(part=>part&&part!=="."&&part!=="..")&&!/[\\:\u0000-\u001f]/u.test(file.path)&&!expected.has(file.path),"Safe unique preview path required");
    expected.set(file.path,file);
  }
  return expected;
}

export async function assertVerifiedPreview(preview,files,signal,progress=()=>{}) {
  const expected=previewFiles(files);
  let done=0;
  const walk=async(directory,prefix="")=>{
    for(const entry of await readdir(directory,{withFileTypes:true})) {
      signal.throwIfAborted();
      const name=prefix?prefix+"/"+entry.name:entry.name,path=join(directory,entry.name);
      if(!prefix&&entry.name===".git"&&entry.isDirectory())continue;
      if(!prefix&&(entry.name==="CNAME"||entry.name===".static-site.json")&&entry.isFile())continue;
      if(entry.isDirectory()){await walk(path,name);continue;}
      const file=expected.get(name);assert.ok(entry.isFile()&&file,"Unexpected preview file: "+name);
      const before=await lstat(path,{bigint:true});assert.ok(before.isFile()&&!before.isSymbolicLink(),"Regular preview file required");
      const hash=createHash("sha256");let size=0;
      for await(const chunk of createReadStream(path,{signal})){hash.update(chunk);size+=chunk.length;}
      const after=await lstat(path,{bigint:true});
      assert.ok(before.dev===after.dev&&before.ino===after.ino&&before.size===after.size&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs&&size===file.bytes&&hash.digest("hex")===file.sha256,"Preview changed after browser proof: "+name);
      expected.delete(name);progress(++done,files.length);
    }
  };
  await walk(preview);assert.equal(expected.size,0,"Preview files missing after browser proof");
}

export async function completeVisualStage(request,{verify,close,publish,reportError,checkPreview=async()=>{},onRetained=()=>{}}) {
  let failure,failed=false,closed=false,proved=false,proof;
  try { await verify(); } catch(error) { failed=true;failure=error; }
  try { await close();closed=true; } catch(error) { if(!failed){failed=true;failure=error;} }
  if(closed&&!request.signal.aborted) {
    try { proved=await hasVisualReceipt(request);if(!failed&&!proved)throw Error("Fresh visual receipt required"); }
    catch(error) { if(!failed){failed=true;failure=error;} }
    if(!failed)try { await publish(); } catch(error) { failed=true;failure=error; }
    if(failed&&proved&&!request.signal.aborted)try { await checkPreview();proof=await retainVisualProof(request);if(proof)onRetained(proof); }
    catch(error) { if(!failed){failed=true;failure=error;}else reportError(error); }
  }
  request.signal.throwIfAborted();
  if(failed)throw failure;
  return proof;
}
