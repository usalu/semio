import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),destination=join(generated,"nq"),hash=(b:Uint8Array|string)=>createHash("sha256").update(b).digest("hex"),stages=[
 ["mw","f599dc53b2108a6078f0984062b4ddb4f366198ed74289055b5e87874d8f7639","82bc91ff5d777cc443e11de91ffd2561b12cc9d765af97febe26710ce3c0c0c9"],
 ["np","16366a3864e95a03e1610e51480b4627cc0eeb398e1d1177e8a4077c01349937","5673c6260c92421d80b913b59f3ff197c4bc8c67bfcc14c2ca987f4cdb20c81b"],
 ["nn","602d5a51b37777275c80e55b42e0c5eb449f6161a110acc1cd1dd823b4cbebc9","1b1eddfdabdf6f591387b52382b5c76da5f925a2568ccfbaec242e7b44e1da1a"],
 ["mp","7a8b5607ccb8e48ab4681708b679a6dbf8fc266bfb16eb8a5b8f5c1aec83fe41","91439b6b2d7514142548f8ea385e95be05c5a7872d600bbdbd661346f96672c4"],
 ["r","9a0ab0a9553cd3e6bbd587f87c05d697289fe58c865024ed0f1cbaf5966064e5","3b6f673c0b6a89e0ad2851e62a3266a3949ed04fa8514bf4b3b6390914bb4fda"],
] as const;
const physical=async(p:string)=>{try{const stat=await lstat(p);assert(stat.isFile()&&!stat.isSymbolicLink(),p);return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}},equal=(a:Buffer|null,b:Buffer|null)=>a===null?b===null:b!==null&&a.equals(b);
const source=new Map<string,string>(),layers=new Map<string,{meta:any;files:Map<string,Buffer>}>();
for(const [id,manifestPin,treePin] of stages){
 const stage=join(generated,id),tree=join(stage,"tree"),manifest=await readFile(join(stage,"stage.json"));assert.equal(hash(manifest),manifestPin,id);source.set(join(stage,"stage.json"),manifestPin);const meta=JSON.parse(manifest.toString());assert.equal(meta.id,id);
 const files=new Map<string,Buffer>();for(const entry of await readdir(tree,{recursive:true,withFileTypes:true})){if(entry.isDirectory())continue;assert(entry.isFile());const file=join(entry.parentPath,entry.name),p=relative(tree,file).split(sep).join("/"),bytes=await readFile(file);files.set(p,bytes);source.set(file,hash(bytes));}
 const inventory=[...files].map(([p,b])=>[p,hash(b)]).sort((a,b)=>a[0]!<b[0]!?-1:a[0]!>b[0]!?1:0);assert.equal(hash(JSON.stringify(inventory)),treePin,id);for(const p of Object.keys(meta.bases))assert(files.has(p)||meta.deletes.includes(p),p);layers.set(id,{meta,files});
}
const prior=layers.get("mw")!,peer=layers.get("np")!,pages=layers.get("nn")!,output=new Map<string,Buffer|null>([...prior.files]),before=new Map<string,Buffer|null>();for(const p of prior.meta.deletes){assert(!output.has(p));output.set(p,null)}
assert.equal(peer.files.size,2);assert.equal(pages.files.size,4);for(const [p,b] of peer.files){assert(output.has(p));output.set(p,b)}
for(const [p,b] of pages.files){const old=output.get(p);assert(old);if(!old.equals(b)){const a=old.toString(),z=b.toString(),needle="releaseAssets?: boolean; staticLocalStorage?: boolean;",replacement="releaseAssets?: boolean; requiresWebGL2?: boolean; staticLocalStorage?: boolean;";assert.equal(a.split(needle).length,2,p);assert.equal(a.replace(needle,replacement),z,p)}output.set(p,b)}
for(const [p,target] of output){const actual=await physical(join(root,p)),base=prior.meta.bases[p]??null,allowed=new Set([base,prior.files.has(p)?hash(prior.files.get(p)!):null,peer.meta.bases[p]??null,pages.meta.bases[p]??null,peer.files.has(p)?hash(peer.files.get(p)!):null,pages.files.has(p)?hash(pages.files.get(p)!):null].filter(x=>x!==null));const actualHash=actual&&hash(actual);assert(actualHash===null?base===null||target===null:allowed.has(actualHash),"Unexpected live source drift: "+p);before.set(p,actual);}
for(const id of ["mp","r"]){const {meta,files}=layers.get(id)!;for(const [p,b] of files){assert(!output.has(p),"Transport overlaps gate: "+p);const actual=await physical(join(root,p)),actualHash=actual&&hash(actual);assert(actualHash===(meta.bases[p]??null)||actualHash===hash(b),"Transport source drift: "+p);before.set(p,actual)}}
const verify=async()=>{for(const [p,h] of source)assert.equal(hash(await readFile(p)),h,"Input changed: "+p);for(const [p,b] of before)assert(equal(await physical(join(root,p)),b),"Live changed: "+p)};
assert.equal(await physical(join(destination,"stage.json")),null);await verify();await mkdir(destination);
try{
 const bases:Record<string,string>={},deletes:string[]=[];let writes=0,maxPath=0;
 for(const [p,b] of output){const old=before.get(p)!;if(old){const sha=hash(old);bases[p]=sha;const target=join(destination,"base",sha);await mkdir(dirname(target),{recursive:true});try{await writeFile(target,old,{flag:"wx"})}catch(e){if((e as NodeJS.ErrnoException).code!=="EEXIST")throw e;assert.equal(hash(await readFile(target)),sha)}}if(b===null){if(old)deletes.push(p);continue}const target=join(destination,"tree",p);maxPath=Math.max(maxPath,resolve(target).length);assert(resolve(target).length<=256,"Stage path too long: "+p);await mkdir(dirname(target),{recursive:true});await writeFile(target,b,{flag:"wx"});writes++;}
 await verify();const manifest=Buffer.from(JSON.stringify({version:1,id:"nq",lane:"agent",title:"Verify reconciled Jack native publication source",bases,deletes},null,2)+"\n");await writeFile(join(destination,"stage.json"),manifest,{flag:"wx"});console.log(JSON.stringify({stage:"nq",manifest:hash(manifest),writes,deletes:deletes.length,maxPath,prerequisites:["mp","r"]}));
}catch(e){await rm(destination,{recursive:true,force:true});throw e}
