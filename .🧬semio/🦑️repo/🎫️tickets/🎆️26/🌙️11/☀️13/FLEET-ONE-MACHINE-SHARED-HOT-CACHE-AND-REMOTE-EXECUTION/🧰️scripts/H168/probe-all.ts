import {readFileSync,writeFileSync} from "node:fs";
import {remoteCacheFetchV1,resolveAuthorisedRemoteCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts";
const root="/Users/ueli/Documents/semio",dir=process.argv[2]!;
const found=await resolveAuthorisedRemoteCacheV1({...process.env,SEMIO_WORKSPACE_ROOT:root} as never,{root}),r=found.resolution!;
const settings=readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:r.contract.endpoint,SEMIO_REMOTE_CACHE_INSTANCE:r.contract.instance,SEMIO_REMOTE_CACHE_ACCESS:"read-only"})!;
const client=createFleetClientV1(settings,{fetch:remoteCacheFetchV1(r.environment,{root})});
const rep=(JSON.parse(readFileSync(dir+"/allmiss.json","utf8")) as any[]).filter(x=>x.remote) as {crate:string;remote:string}[];
const res:Record<string,number>={};const rows:any[]=[];
for(const row of rep){let s:string;try{const ar=await client.getResult(row.remote);s=typeof ar==="string"?"string:"+ar.slice(0,30):ar===undefined||ar===null?"absent":"present";}catch(e){s="error:"+String(e).slice(0,40);}res[s]=(res[s]??0)+1;rows.push({...row,s});}
writeFileSync(dir+"/probeall.json",JSON.stringify(rows));console.log(JSON.stringify(res));
