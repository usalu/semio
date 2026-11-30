import {readRemoteExecutionFleetFactsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";
let raw:any;
const base:typeof fetch=async(input,init)=>{const response=await fetch(input,init);if(String(input).endsWith("/v1/fleet/load"))raw=await response.clone().json();return response;};
await readRemoteExecutionFleetFactsV1({root:"/Users/ueli/Documents/semio",environment:process.env},base);
const rows=(raw?.machines??[]).map((m:any)=>({o:m.origin,load:m.load,cores:m.capacity?.cores,lpc:m.load!=null?+(m.load/m.capacity.cores).toFixed(2):null,w:m.worker?.state,why:m.worker?.why?.code,need:m.need,keys:Object.keys(m).join(",")}));
console.log(JSON.stringify(rows,null,0).replaceAll("},{","},\n{"));
