import {join,relative,sep} from "node:path";
import {Worker} from "node:worker_threads";
import type {SealedLiveExactEntriesV1,SealedLiveExactV1} from "../🟦️.ts";

type Resolutions=Readonly<{root:string;files:readonly Readonly<{path:string;imports:Readonly<Record<string,string>>}>[]}>;
type Sealed=Readonly<{__semioCapturedReaderV1?:(path:string)=>Uint8Array|undefined;__semioCapturedSelectionV1?:Readonly<{resolutions:Resolutions}>}>;

const boot=`const{workerData}=require("node:worker_threads");const images=new Map(Object.entries(workerData.images));Bun.plugin({name:"semio-sealed-proof",setup(build){build.onLoad({filter:/\\.(?:[cm]?[jt]sx?|json)$/},args=>{const contents=images.get(args.path);if(contents===undefined)throw Error("not captured: "+args.path);if(!args.path.endsWith(".json"))return{contents,loader:"ts"};const value=JSON.parse(contents);return{exports:{...value,default:value},loader:"object"};});}});import(workerData.entry);`;

/** 📦️ The captured Source of `entry` and of everything it imports, when this process runs from a sealed snapshot: the thread is then given these bytes and reads no live file, so live code can never certify itself. `undefined` in a process that runs the live Source. */
function sealedImagesV1(entry:string):Readonly<Record<string,string>>|undefined{
 const{__semioCapturedReaderV1:read,__semioCapturedSelectionV1:selection}=globalThis as Sealed;
 if(read===undefined||selection===undefined)return undefined;
 const{root,files}=selection.resolutions,imports=new Map(files.map(file=>[file.path,file.imports])),images:Record<string,string>={},todo=[relative(root,entry).split(sep).join("/")];
 while(todo.length>0){
  const path=todo.pop()!,file=join(root,path);
  if(images[file]!==undefined)continue;
  const bytes=read(file);
  if(bytes===undefined)throw Error("not captured: "+path);
  images[file]=Buffer.from(bytes).toString("utf8");
  for(const target of Object.values(imports.get(path)??{}))if(imports.has(target))todo.push(target);
 }
 return images;
}

/** 🛫️ Runs the live-exact proof on its own thread, off the loop of the caller. In a sealed process the thread runs the captured Source of the same snapshot, else the live one. An error, a thread that ends without an answer, `milliseconds` elapsed or an aborted `signal` answer `unavailable` (the thread is terminated), so the caller promotes as it would without a proof.
 * @see ../🟦️.ts */
export function proveSealedLiveExactV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;entries?:SealedLiveExactEntriesV1;milliseconds:number;signal:AbortSignal}>):Promise<SealedLiveExactV1>{
 const unavailable=(detail:unknown):SealedLiveExactV1=>({exact:false,reason:"unavailable",detail:String((detail as Error)?.message??detail).slice(-300)});
 if(input.signal.aborted)return Promise.resolve(unavailable("cancelled"));
 return new Promise<SealedLiveExactV1>(answer=>{
  let thread:Worker;
  try{
   const entry=join(import.meta.dir,"🧵️thread","🟦️.ts"),images=sealedImagesV1(entry),workerData={root:input.root,environment:{...input.environment},...input.entries===undefined?{}:{entries:input.entries}};
   thread=images===undefined?new Worker(entry,{workerData}):new Worker(boot,{eval:true,workerData:{...workerData,entry,images}});
  }catch(error){answer(unavailable(error));return;}
  const finish=(proof:SealedLiveExactV1):void=>{clearTimeout(limit);input.signal.removeEventListener("abort",stop);void thread.terminate();answer(proof);},stop=():void=>finish(unavailable("cancelled")),limit=setTimeout(()=>finish(unavailable(`no answer in ${input.milliseconds} ms`)),input.milliseconds);
  limit.unref?.();input.signal.addEventListener("abort",stop,{once:true});
  thread.once("message",(value:SealedLiveExactV1)=>finish(value));
  thread.once("error",error=>finish(unavailable(error)));thread.once("exit",code=>finish(unavailable(`thread exited ${code}`)));
 });
}
