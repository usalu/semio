import {meshCallV1,meshDirectoryV1,meshReadStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {readFileSync} from "node:fs";
import {join} from "node:path";
export async function call(peer,verb,input,timeoutSeconds=120){
 const directory=meshDirectoryV1(),origin=JSON.parse(readFileSync(join(directory,"origin.json"),"utf8")),row=meshReadStoreV1(origin.storeRoot).roster.find(item=>item.originId===peer);
 if(row===undefined)return {status:-1,error:"not in the roster"};
 return meshCallV1({peer:row,verb,args:[],directory,timeoutSeconds,stdin:input===undefined?undefined:s=>{s.end(JSON.stringify(input));}});
}
if(import.meta.main){const [peer,verb,json]=process.argv.slice(2),o=await call(peer,verb,json===undefined?undefined:JSON.parse(json));console.log(JSON.stringify({status:o.status,error:o.error,answer:o.answer}).slice(0,Number(process.env.CAP??3000)));}
