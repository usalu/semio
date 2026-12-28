import {modulePathFindingsV1,type ModulePathFindingV1} from "../../../🏗️build/🚧️limits/🧭️module-paths/🟦️.ts";

/** 🧭️ Checks the same ordered Rust paths in cancellable, visibly progressing batches. */
export async function modulePathsPreflightV1(root:string,files:readonly string[],progress:(line:string)=>void,signal?:AbortSignal,options:Readonly<{batchSize?:number;read?:(path:string)=>Uint8Array|null;findings?:readonly ModulePathFindingV1[]}>={}):Promise<readonly ModulePathFindingV1[]>{
 const paths=[...new Set(files)].sort(),size=options.batchSize??128,found:ModulePathFindingV1[]=[];
 if(!Number.isSafeInteger(size)||size<1)throw new RangeError("Positive module path batch size required");
 signal?.throwIfAborted();
 for(let at=0;at<paths.length;at+=size){
  signal?.throwIfAborted();
  const batch=paths.slice(at,at+size),selected=new Set(batch);
  found.push(...options.findings===undefined?modulePathFindingsV1(root,batch,undefined,options.read):options.findings.filter(row=>selected.has(row.file)));
  progress(`source paths ${Math.min(at+size,paths.length)}/${paths.length}`);
  await new Promise<void>(resolve=>setTimeout(resolve,0));
 }
 signal?.throwIfAborted();
 return found;
}
