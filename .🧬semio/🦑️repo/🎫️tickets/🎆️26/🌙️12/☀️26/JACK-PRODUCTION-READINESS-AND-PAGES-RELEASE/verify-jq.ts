import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),hash=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex"),read=async(path:string)=>await readFile(path),stage=async(name:string)=>JSON.parse((await read(join(gen,name,"stage.json"))).toString());
async function files(dir:string,prefix=""):Promise<string[]>{const result:string[]=[];for(const e of await readdir(join(dir,prefix),{withFileTypes:true})){const path=join(prefix,e.name);if(e.isDirectory())result.push(...await files(dir,path));else if(e.isFile())result.push(path);else throw Error(`Unexpected entry: ${path}`);}return result;}
const [jo,bt,jq]=await Promise.all([stage("jo"),stage("bt"),stage("jq")]),[jpaths,bpaths,qpaths]=await Promise.all([files(join(gen,"jo/tree")),files(join(gen,"bt/tree")),files(join(gen,"jq/tree"))]),all=new Set([...jpaths,...bpaths]);
assert.equal(hash(await read(join(gen,"jo/stage.json"))),"84d15c6977f0beb5405b2be85c90e0dbb6cc800734d28f6a5448bb4a4cbf2626");assert.equal(jq.id,"jq");assert.equal(jq.after,undefined);assert.deepEqual(jq.deletes,jo.deletes);assert.deepEqual(jq.bases,{...jo.bases,...bt.bases});assert.deepEqual(qpaths.sort(),[...all].sort());
for(const path of qpaths){const owner=bpaths.includes(path)?"bt":"jo";assert.equal(hash(await read(join(gen,"jq/tree",path))),hash(await read(join(gen,owner,"tree",path))),path);assert.ok(join(gen,"jq/tree",path).length<=256);}
for(const [path,base] of Object.entries(jq.bases))assert.equal(hash(await read(path)),base,path);
console.log(JSON.stringify({files:qpaths.length,exactJoFiles:qpaths.filter(p=>!bpaths.includes(p)).length,exactBtFiles:bpaths.length,baseCount:Object.keys(jq.bases).length,deletes:jq.deletes.length,maximum:Math.max(...qpaths.map(p=>join(gen,"jq/tree",p).length)),joStageSha256:hash(await read(join(gen,"jo/stage.json"))),btStageSha256:hash(await read(join(gen,"bt/stage.json"))),jqStageSha256:hash(await read(join(gen,"jq/stage.json")))}));
