import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
type Output=Readonly<{path:string;owner:string}>;
type Tool=Output&Readonly<{id:string}>;
type Plan=Readonly<{version:1;inputs:readonly Output[];tools:readonly Tool[];canvas:readonly Output[];font:Output}>;

/** 🎯️ Matches every selected Vite input to exactly one authored native producer. */
export function nativeSiteToolSelectionV1(value:unknown):readonly string[]{
 if(validateJsonSchemaSubset(schema,value,schema).length)throw Error("Closed native site producer plan required");const plan=value as Plan,byPath=new Map<string,Readonly<{owner:string;id?:string;required:boolean}>>(),ids=new Set<string>();
 const add=(row:Output,id?:string)=>{if(byPath.has(row.path)||id!==undefined&&ids.has(id))throw Error("Distinct native site producers required");byPath.set(row.path,{owner:row.owner,...id===undefined?{}:{id},required:id===undefined});if(id!==undefined)ids.add(id)};
 for(const row of plan.tools)add(row,row.id);for(const row of plan.canvas)add(row);add(plan.font);
 const seen=new Set<string>();for(const row of plan.inputs){const found=byPath.get(row.path);if(seen.has(row.path)||!found||found.owner!==row.owner)throw Error("Every Vite input requires its exact native producer");seen.add(row.path)}
 for(const [path,row]of byPath)if(row.required&&!seen.has(path))throw Error("Complete Canvas and font inputs required");
 const selected=plan.tools.filter(row=>seen.has(row.path)).map(row=>row.id);if(!selected.length)throw Error("At least one native browser tool required");return Object.freeze(selected);
}

/** 📦️ Publishes pinned components separately and retains the final browser support generation. */
export async function runNativeSiteComponentPublicationsV1(ports:Readonly<{signal:AbortSignal;components:readonly string[];pinned:boolean;produce:(components:readonly string[],retainedSupport:boolean)=>Promise<void>}>):Promise<void>{
 if(!ports.components.length)throw Error("Nonempty native site component roster required");
 const selections=ports.pinned?ports.components.map(id=>[id]):[ports.components];
 for(const [index,components] of selections.entries()){
  ports.signal.throwIfAborted();
  await ports.produce(components,index===selections.length-1);
 }
 ports.signal.throwIfAborted();
}

/** 🧭️ Runs finite site stages in order, stopping immediately on failure or cancellation. */
export async function runNativeSiteStagesV1<I,R>(ports:Readonly<{signal:AbortSignal;describe:()=>Promise<void>;session:()=>Promise<void>;inputs:()=>Promise<I>;producers:(inputs:I,next:()=>Promise<R>)=>Promise<R>;build:(inputs:I)=>Promise<R>}>):Promise<R>{
 ports.signal.throwIfAborted();await ports.describe();ports.signal.throwIfAborted();await ports.session();ports.signal.throwIfAborted();const inputs=await ports.inputs();ports.signal.throwIfAborted();let live=true,pending:Promise<R>|undefined;const next=()=>{if(!live||pending)throw Error("One live native site build required");ports.signal.throwIfAborted();return pending=Promise.resolve().then(()=>ports.build(inputs))};try{await ports.producers(inputs,next);if(!pending)throw Error("Native site build was not run");return await pending}finally{live=false;if(pending)await pending}
}

/** 🧊️ Opens retained source custody only after the component compiler has settled. */
export async function runPinnedComponentStagesV1<L,R>(ports:Readonly<{signal:AbortSignal;describe:()=>Promise<void>;withLane:(body:(lane:L)=>Promise<R>)=>Promise<R>;finish:(lane:L)=>Promise<R>}>):Promise<R>{
 ports.signal.throwIfAborted();await ports.describe();ports.signal.throwIfAborted();let live=true,pending:Promise<R>|undefined;try{await ports.withLane(lane=>{if(!live||pending)throw Error("One live frozen site lane required");ports.signal.throwIfAborted();return pending=Promise.resolve().then(()=>ports.finish(lane))});if(!pending)throw Error("Frozen site lane was not used");return await pending}finally{live=false;if(pending)await pending}
}
