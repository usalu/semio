import assert from "node:assert/strict";
import {join} from "node:path";
import {lstat,readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {proveFinalRowsV1,publicationPhysicalHashV1,readJackPublicationRowsV1} from "./o1-final-proof";
import {verifyEditorReleaseSourceV1} from "./editor-release-source";

type Row=Readonly<{path:string;sha:string}>;
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
export const r2StageDigest="f95fc60259c2e03e8df74540dd57162b85cfa99b5e1a72ef39e02903e529419b";
export const o12StageId="o12";
const nzStage="08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0";
const hashPattern=/^[a-f0-9]{64}$/u;
async function physical(path:string){const info=await lstat(path);assert(info.isFile()&&!info.isSymbolicLink(),path);return readFile(path)}

/** 🔃 Replaces just the verified transport projection with the reconciled native worker. */
export async function readJackPublicationRowsV2(generated:string){
 const [before,corrected]=await Promise.all([readJackPublicationRowsV1(generated),verifyEditorReleaseSourceV1(generated,"nz")]);
 const dir=join(generated,"r2"),manifestPath=join(dir,"stage.json");
 const bytes=await physical(manifestPath);
 assert.equal(sha(bytes),r2StageDigest);
 const stage=JSON.parse(bytes.toString("utf8"));
 assert.equal(stage.id,"r2");
 assert.deepEqual(stage.deletes,[]);
 assert.deepEqual(Object.keys(stage.bases).sort(),before.r.map(row=>row.path).sort());
 assert.deepEqual(Object.keys(stage.blobs).sort(),Object.keys(stage.bases).sort());
 const r:Row[]=[];
 let worker=0;
 for(const row of before.r){
  const after=stage.blobs[row.path],base=stage.bases[row.path];
  assert.match(after,hashPattern);
  assert.equal(sha(await physical(join(dir,"blob",after))),after);
  if(after!==row.sha){
   assert.match(row.path,/actor-loading-and-replies/u);
   assert.equal(base,"2014daafb3080df3cc536b651de48bb19bc3b25f5537e8fa89b9692132fba0e1");
   assert.equal(sha(await physical(join(dir,"base",base))),base);
   assert.equal(after,"abc3456ca0d1e8729438aba6a7c964ff180f87d69eb31e5331e16c18a8449150");
   worker++;
  }else assert.equal(base,null);
  r.push({path:row.path,sha:after});
 }
 assert.equal(worker,1);
 assert((await physical(manifestPath)).equals(bytes),"r2 manifest changed");
 const replacements=new Map(r.map(row=>[row.path,row]));
 const candidate=new Map(corrected.corrected),fixes=corrected.replacements;
 assert.equal(candidate.size,before.files.length);
 const files=before.files.map(row=>{const digest=candidate.get(row.path);assert(digest,row.path);assert.equal(digest,fixes.has(row.path)?sha(fixes.get(row.path)!):row.sha,row.path);return {path:row.path,sha:digest}});
 return {...before,files,r,transport:before.transport.map(row=>replacements.get(row.path)??row)};
}

/** 🧾 Proves the complete reconciled publication target, including peer files and deletions. */
export async function proveJackPublicationSuccessorV1(root:string,generated:string,verifyCaptured?:(files:readonly Row[])=>Promise<void>){
 const rows=await readJackPublicationRowsV2(generated);
 const {files,deletes,transport,peers}=rows,all=[...files,...transport,...peers];
 await proveFinalRowsV1(all,deletes,path=>publicationPhysicalHashV1(root,path));
 await verifyCaptured?.(all);
 assert.deepEqual(await readJackPublicationRowsV2(generated),rows);
 return {files:files.length,deletes:deletes.length,transport:transport.length,peers:peers.length};
}
type TransitionEntry=Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null}>;
/** 🗃️ Reads the exact native predecessor that supplies the initial publication source. */
export async function readJackNativePublicationRowsV1(generated:string){
 const native=await verifyEditorReleaseSourceV1(generated,"nt");
 const manifest=await physical(join(generated,native.id,"stage.json"));
 assert.equal(sha(manifest),native.manifestSha256);
 const stage=JSON.parse(manifest.toString("utf8"));
 assert.equal(stage.id,native.id);
 const files=native.corrected.map(([path,sha])=>({path,sha}));
 assert.equal(stage.deletes.length,4);
 return {files,deletes:stage.deletes as readonly string[]};
}
/** 🧰 Computes the exact remaining writes and deletions after the authenticated NT publication. */
export async function readJackPublicationTransitionV1(generated:string):Promise<readonly TransitionEntry[]>{
 const [{files,deletes},initial,nz]=await Promise.all([
  readJackPublicationRowsV2(generated),
  readJackNativePublicationRowsV1(generated),
  physical(join(generated,"nz","stage.json")),
 ]);
 assert.equal(sha(nz),nzStage);
 const stage=JSON.parse(nz.toString("utf8"));
 const originals=new Map<string,string|null>(initial.files.map(row=>[row.path,row.sha]));
 for(const path of initial.deletes){assert(!originals.has(path));originals.set(path,null)}
 const target=new Map<string,string|null>(files.map(row=>[row.path,row.sha]));
 for(const path of deletes){assert(!target.has(path));target.set(path,null)}
 for(const [path,before] of originals){assert(target.has(path),path);if(before===null)assert.equal(target.get(path),null,path)}
 const changes:TransitionEntry[]=[];
 for(const [path,after] of target){
  const base=originals.has(path)?originals.get(path)!:stage.bases[path]??null;
  if(base!==after)changes.push({path,op:after===null?"delete":"write",base,after});
 }
 return Object.freeze(changes.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0));
}
