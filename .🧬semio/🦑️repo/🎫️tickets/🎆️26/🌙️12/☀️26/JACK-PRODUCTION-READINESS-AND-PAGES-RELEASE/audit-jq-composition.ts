import {createHash} from "node:crypto";
import {readFile,readdir,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),hash=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex"),h=async(p:string)=>hash(await readFile(p));
const stages=await Promise.all(["jo","bt"].map(async name=>({name,dir:join(gen,name),stage:await Bun.file(join(gen,name,"stage.json")).json()})));
async function files(dir:string,prefix=""):Promise<string[]>{const result:string[]=[];for(const e of await readdir(join(dir,prefix),{withFileTypes:true})){const path=join(prefix,e.name);if(e.isDirectory())result.push(...await files(dir,path));else if(e.isFile())result.push(path);}return result;}
const all=new Map<string,string[]>();
for(const s of stages){const paths=await files(join(s.dir,"tree"));let drift=0;for(const [path,base] of Object.entries(s.stage.bases)){let actual=null;try{actual=await h(path)}catch{}if(actual!==base){drift++;console.log(JSON.stringify({kind:"drift",stage:s.name,path,base,actual}));}}for(const path of paths){const owners=all.get(path)??[];owners.push(s.name);all.set(path,owners)}console.log(JSON.stringify({stage:s.name,count:paths.length,bases:Object.keys(s.stage.bases).length,deletes:s.stage.deletes,drift}));}
for(const [path,owners] of all){const target=join(gen,"jq/tree",path);if(target.length>256)console.log(JSON.stringify({kind:"long",length:target.length,path}));if(owners.length>1)console.log(JSON.stringify({kind:"overlap",path,jo:await h(join(gen,"jo/tree",path)),bt:await h(join(gen,"bt/tree",path)),live:await h(resolve(path))}));}
console.log(JSON.stringify({maximum:Math.max(...[...all.keys()].map(path=>join(gen,"jq/tree",path).length)),count:all.size}));
