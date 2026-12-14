/** 📌 Binds the complete landed PDF stage to the bytes of a held repository source cut. */
import {createHash} from "node:crypto";
import {createReadStream,lstatSync,readFileSync,realpathSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {createInterface} from "node:readline";
import {pathToFileURL} from "node:url";

type Entry = Readonly<{path:string;op:"write"|"delete";after:string|null}>;
type Manifest = Readonly<{version:1;stage:string;digest:string;entries:readonly Entry[]}>;
const digestPattern = /^[a-f0-9]{64}$/u;
const sha = (bytes:string|Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const entryDigest = (stage:string,entries:readonly Entry[]) => sha(JSON.stringify([stage,entries]));
const missing = (error:unknown) => (error as NodeJS.ErrnoException).code==="ENOENT";

function readManifest(path:string):Manifest {
 const manifest=JSON.parse(readFileSync(path,"utf8")) as Manifest;
 if(manifest.version!==1||typeof manifest.stage!=="string"||!Array.isArray(manifest.entries)||!manifest.entries.length||
    manifest.digest!==entryDigest(manifest.stage,manifest.entries)) throw Error("Invalid landed-stage manifest");
 const seen=new Set<string>();
 for(const entry of manifest.entries) {
  if(typeof entry.path!=="string"||entry.path.includes("\\")||entry.path.includes(":")||
     entry.path.split("/").some(part=>part===""||part==="."||part==="..")||seen.has(entry.path)||
     !(entry.op==="write"&&typeof entry.after==="string"&&digestPattern.test(entry.after)||
       entry.op==="delete"&&entry.after===null)) throw Error("Invalid landed-stage entry");
  seen.add(entry.path);
 }
 return manifest;
}

function readPhysical(root:string,path:string) {
 const file=join(root,...path.split("/"));
 let before;
 try {before=lstatSync(file,{bigint:true});}
 catch(error) {if(missing(error))return null;throw error;}
 if(!before.isFile()||realpathSync(file)!==file) throw Error(`Expected a physical file: ${path}`);
 const digest=sha(readFileSync(file)),after=lstatSync(file,{bigint:true});
 if(before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||
    before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs||
    realpathSync(file)!==file) throw Error(`File changed during verification: ${path}`);
 return digest;
}

function verifyPhysical(root:string,entries:readonly Entry[]) {
 const physical=realpathSync(root);
 for(const entry of entries) if(readPhysical(physical,entry.path)!==entry.after)
  throw Error(`Landed bytes differ: ${entry.path}`);
}

async function verifyRows(root:string,rowsName:string,manifest:Manifest) {
 const expected=new Map(manifest.entries.map(row=>[row.path,row.after]));
 const rows=createInterface({input:createReadStream(join(root,rowsName)),crlfDelay:Infinity});
 for await(const row of rows) {
  const [kind,path,sha256]=row.split("\t");
  if(path===undefined||!expected.has(path))continue;
  if(kind!=="f"||expected.get(path)!==sha256)throw Error(`Issued cut row differs: ${path}`);
  expected.delete(path);
 }
 for(const [path,digest] of expected) if(digest!==null)throw Error(`Issued cut is missing ${path}`);
}

async function main(args:readonly string[]) {
 const [command,input,operand]=args,root=realpathSync(process.cwd());
 if(command==="freeze"&&input&&operand&&args.length===3) {
  const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
  const {landChangesetV1}=await import(pathToFileURL(join(root,owner)).href);
  const changeset=landChangesetV1(resolve(input)),stage=changeset.stage.id;
  const entries:Entry[]=changeset.entries.map(({path,op,after}:Entry)=>({path,op,after}));
  if(!entries.length)throw Error("The canonical stage has no changes");
  const manifest:Manifest={version:1,stage,digest:entryDigest(stage,entries),entries};
  writeFileSync(operand,JSON.stringify(manifest,null,1)+"\n",{flag:"wx"});
  console.log(JSON.stringify({stage,entries:entries.length,digest:manifest.digest}));
  return;
 }
 if(command==="verify-live"&&input&&args.length===2) {
  const manifest=readManifest(input);
  verifyPhysical(root,manifest.entries);
  console.log(JSON.stringify({stage:manifest.stage,entries:manifest.entries.length,digest:manifest.digest}));
  return;
 }
 if(command==="verify-cut"&&input&&operand&&digestPattern.test(operand)&&args.length===3) {
  const owner="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
  const snapshot=await import(pathToFileURL(join(root,owner)).href),manifest=readManifest(input);
  const id=snapshot.checkoutSnapshotIdV1(operand);
  const source=join(snapshot.checkoutSnapshotBaseOfV1(root,id),id);
  const control=new AbortController();
  const stop=()=>control.abort();
  process.once("SIGINT",stop);
  try {
   await snapshot.withExistingCheckoutSnapshotV1(root,source,control.signal,async (held:{digest:string;root:string})=>{
    if(held.digest!==operand)throw Error("The held generation differs from the issued source cut");
    await verifyRows(held.root,snapshot.checkoutSnapshotProtocolV1().rowsName,manifest);
    verifyPhysical(held.root,manifest.entries);
    const after=await snapshot.requireCheckoutSnapshotRootV1(held.root,root);
    if(after.digest!==operand)throw Error("The issued cut changed during verification");
    console.log(JSON.stringify({stage:manifest.stage,entries:manifest.entries.length,digest:manifest.digest,sourceCutDigest:operand}));
   });
  } finally {process.removeListener("SIGINT",stop);}
  return;
 }
 throw Error("Usage: freeze <stage> <manifest> | verify-live <manifest> | verify-cut <manifest> <issued-cut-digest>");
}

if(import.meta.main)await main(process.argv.slice(2));
export {entryDigest,readManifest,verifyPhysical,verifyRows};
