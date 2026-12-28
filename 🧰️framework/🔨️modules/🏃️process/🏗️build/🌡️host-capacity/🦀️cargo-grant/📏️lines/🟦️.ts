/** 🗃️ The measured source lines of this machine, kept between processes: a count is reused while every file and directory it rests on has its size and modification time.
 * @see ./🧬️schema/🔣️.json */
import {readFileSync} from "node:fs";
import {mkdir,rename,stat,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
type Stamp=readonly [path:string,size:number,modifiedMs:number];
type Row=Readonly<{kloc:number;stamps:readonly Stamp[]}>;
/** 🔬️ Measures one root source afresh and tells every path the count rests on before it reads it. */
export type SourceMeasureV1=(source:string,seen:(path:string)=>void)=>Promise<number>;
const measureSources:SourceMeasureV1=async(source,seen)=>(await import("./🔬️measure/🟦️.ts")).measureSourceKlocV1(source,seen);
const stampOf=(path:string):Promise<Stamp>=>stat(path).then(found=>[path,found.size,found.mtimeMs] as const,()=>[path,-1,0] as const);

/** 📏️ The line counter of one asking process over the cache in `directory`: `klocOf` answers from it, `save` writes what was measured anew. A cache that cannot be read or written only costs the measuring. */
export function sourceLinesCacheV1(directory:string,measure:SourceMeasureV1=measureSources):Readonly<{klocOf(source:string):Promise<number>;save():Promise<void>}>{
 const path=join(directory,policy.file);
 const rows=new Map<string,Row>();let changed=false;
 try{const stored=JSON.parse(readFileSync(path,"utf8")) as {version?:number;sources?:Record<string,Row>};if(stored.version===policy.version)for(const [source,row] of Object.entries(stored.sources??{}))rows.set(source,row);}catch{rows.clear();}
 const holds=async(row:Row):Promise<boolean>=>(await Promise.all(row.stamps.map(async([file,size,modifiedMs])=>{const now=await stampOf(file);return now[1]===size&&now[2]===modifiedMs;}))).every(Boolean);
 return Object.freeze({
  async klocOf(source:string):Promise<number>{
   const entry=resolve(source),row=rows.get(entry);
   if(row&&await holds(row))return row.kloc;
   const stamps=new Map<string,Promise<Stamp>>();
   const kloc=await measure(entry,file=>{if(!stamps.has(file))stamps.set(file,stampOf(file));});
   rows.set(entry,{kloc,stamps:await Promise.all(stamps.values())});changed=true;
   return kloc;
  },
  async save():Promise<void>{
   if(!changed)return;
   try{
    await mkdir(directory,{recursive:true});
    const pending=path+"."+process.pid;
    await writeFile(pending,JSON.stringify({version:policy.version,sources:Object.fromEntries(rows)}));
    await rename(pending,path);changed=false;
   }catch{changed=true;}
  },
 });
}
