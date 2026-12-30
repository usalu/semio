import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
const candidate=process.argv[2]??"kx";
const plans={kx:{inputs:["jx","ka"],digests:["15b8d9006ac06ec410eda28356717998c27df3d4a86f94315fbbcf8684eb7602","0b7dc178f8021edda6740b6b4cb4023434d484526be1b159ad7328556ff24a59"],count:54},kt:{inputs:["kx","ku"],digests:["ceb05c448cc2455f1f330fbea7ee85d53a86578298e7691dfb4519ebdf808b86","594cc56855d4de06dfe5ba6107d0a95c311195a283fea64fac0ff56f0226dfdc"],count:58}} as const;
assert(candidate==="kx"||candidate==="kt");
const definition=plans[candidate];
const gen=join(import.meta.dirname,"🗑️generated"),destination=join(gen,candidate),hash=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex"),read=async(p:string)=>await readFile(p);
async function files(dir:string,prefix=""):Promise<string[]>{const result:string[]=[];for(const e of await readdir(join(dir,prefix),{withFileTypes:true})){const p=join(prefix,e.name);if(e.isDirectory())result.push(...await files(dir,p));else if(e.isFile())result.push(p);else throw Error(`Unexpected entry: ${p}`)}return result}
const names=definition.inputs,manifests=new Map<string,Buffer>(),stages=new Map<string,any>(),paths=new Map<string,string[]>(),data=new Map<string,Buffer>();
for(const name of names){const bytes=await read(join(gen,name,"stage.json")),stage=JSON.parse(bytes.toString());assert.equal(stage.id,name);assert.equal(stage.after,undefined);manifests.set(name,bytes);stages.set(name,stage);const list=await files(join(gen,name,"tree"));paths.set(name,list);for(const path of list)data.set(`${name}/${path}`,await read(join(gen,name,"tree",path)));}
for(const [index,name] of names.entries())assert.equal(hash(manifests.get(name)!),definition.digests[index]);const jp=paths.get(names[0])!,kp=paths.get(names[1])!;assert.equal(new Set([...jp,...kp]).size,definition.count);
const overlap=kp.filter(p=>jp.includes(p));
if(candidate==="kt"){
 const borrower="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts";
 assert.deepEqual(overlap,[borrower]);
 const received=data.get("ku/"+borrower)!.toString(),previous=data.get("kx/"+borrower)!.toString();
 assert.equal(previous.split("/🏗️producer/🟦️.ts").length,3);
 assert.equal(received,previous.replaceAll("/🏗️producer/🟦️.ts","/📤️.ts"));
}else assert.deepEqual(overlap,[]);
const deletes=[...stages.get(names[0]).deletes,...stages.get(names[1]).deletes];
assert.equal(deletes.length,candidate==="kt"?5:3);assert.equal(new Set(deletes).size,deletes.length);for(const p of deletes)assert.ok(!jp.includes(p)&&!kp.includes(p));
const bases={...stages.get(names[0]).bases};for(const [p,b] of Object.entries(stages.get(names[1]).bases) as [string,string][]){assert.ok(!(p in bases)||bases[p]===b,`Conflicting base: ${p}`);bases[p]=b;}
const trackedLock="🧰️framework/Cargo.lock";
if(candidate==="kt"){
 const live=hash(await read(trackedLock)),old=bases[trackedLock],staged=hash(data.get("kx/"+trackedLock)!);
 assert(live===old||live===staged,"Framework lock differs from the baseline and candidate");
 bases[trackedLock]=live;
}
async function verify(){for(const name of names){assert.equal(hash(await read(join(gen,name,"stage.json"))),hash(manifests.get(name)!));assert.deepEqual((await files(join(gen,name,"tree"))).sort(),[...paths.get(name)!].sort());for(const p of paths.get(name)!)assert.equal(hash(await read(join(gen,name,"tree",p))),hash(data.get(`${name}/${p}`)!));}for(const [p,b] of Object.entries(bases))assert.equal(hash(await read(p)),b,`Changed live base: ${p}`);for(const p of new Set([...jp,...kp]))if(!(p in bases)){let exists=true;try{await read(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")exists=false;else throw e;}assert.equal(exists,false,`New path exists live: ${p}`);}}
await verify();const output=new Map<string,Buffer>();for(const name of names)for(const p of paths.get(name)!)output.set(p,data.get(`${name}/${p}`)!);for(const p of output.keys())assert.ok(join(destination,"tree",p).length<=256,`Path exceeds limit: ${p}`);
await mkdir(destination);try{for(const [p,bytes] of output){const out=join(destination,"tree",p);await mkdir(dirname(out),{recursive:true});await writeFile(out,bytes,{flag:"wx"});}const stage={...stages.get(names[0]),id:candidate,title:"Compose Jack release and local site source proof",bases,deletes};await writeFile(join(destination,"stage.json"),JSON.stringify(stage,null,2)+"\n",{flag:"wx"});for(const [p,bytes] of output)assert.equal(hash(await read(join(destination,"tree",p))),hash(bytes));await verify();console.log(JSON.stringify({files:output.size,addedPaths:kp,bases:Object.keys(bases).length,deletes,maximum:Math.max(...[...output.keys()].map(p=>join(destination,"tree",p).length)),inputs:Object.fromEntries([...manifests].map(([n,v])=>[n,hash(v)])),stage:hash(await read(join(destination,"stage.json")))}));}catch(e){await rm(destination,{recursive:true,force:true});throw e;}
