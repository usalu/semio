import {mkdirSync,writeFileSync,existsSync} from "node:fs";
const root="/Users/ueli/Documents/semio",base=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const {remoteCacheFetchV1,resolveRemoteCacheV1}=await import(base+"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts");
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
const resolution=resolveRemoteCacheV1(environment,{root}),call=remoteCacheFetchV1(environment,{root});
const endpoint=resolution.contract.endpoint.replace(/\/+$/u,""),out=process.argv[2]!;
const get=async(path:string)=>{const r=await call(endpoint+path,{signal:AbortSignal.timeout(60000)});if(r.status!==200)throw Error(path+" "+r.status);return r;};
const list=(await(await get("/evidence")).json()) as {evidence:any[]};
writeFileSync(out+"/list.json",JSON.stringify(list));
let done=0;
for(const row of list.evidence){if(row.sort!=="unit")continue;const dir=out+"/"+row.id;mkdirSync(dir,{recursive:true});
 for(const file of row.files){if(!file.stored||existsSync(dir+"/"+file.name))continue;try{writeFileSync(dir+"/"+file.name,new Uint8Array(await(await get(`/evidence/${row.id}/${file.name}`)).arrayBuffer()));}catch(error){console.log(row.id,file.name,String(error));}}
 if(++done%10===0)console.log(done);}
console.log("units",done);
