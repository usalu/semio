import{NATIVE_DIRECTORY_SHARED_READ_POLICY_V1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {createRepositoryGraphReaderV1} from "../../🕰️generations/🤲️leased-files/📖️reader.ts";
import{join}from"node:path";
import{createTaskRecorderV1}from"./🧾️records.mjs";

/** 🏭️ The task state of the host service: per workspace the shared workspace graph (the one the closure settler runs on) and the recorder below `<root>/.cache/b/g/m/task-keys`, both over the host content store. Everything they read below the graph image (node store, stat index, task keys) belongs inside `leased(body)`: it runs `body` under the shared lease of the image (one reader per workspace, one lease per burst) and closes the part-id descriptor of the settler before the lease is given back. */
export function createHostTaskStateV1({cas,settle,signal}){
 const readers=new Map();
 signal.addEventListener("abort",()=>{const closing=[...readers.values()].map(reader=>reader.close());readers.clear();void Promise.allSettled(closing);},{once:true});
 return async({root})=>{
  signal.throwIfAborted();
  let reader=readers.get(root);
  if(reader===undefined){reader=createRepositoryGraphReaderV1(root,signal,NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds);readers.set(root,reader);}
  const shared=reader;
  return shared.run(async()=>{
   signal.throwIfAborted();
   const cacheRoot=join(shared.imageDirectory,"m"),settler=settle({workspaceRoot:root,cacheRoot,blobs:cas});
   return{graph:settler.graph,recorder:createTaskRecorderV1({directory:join(cacheRoot,"task-keys"),cas}),leased:body=>shared.run(async()=>{
    signal.throwIfAborted();
    try{return await body();}finally{settler.releaseFiles();}
   })};
  });
 };
}
