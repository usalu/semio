/** 📣️ Renews the published work list of the running wave without a graph read, by the same function the reading machine renews it with (`publishOwnerPoolV1`): the same wave, the same owners, only its time is new, so the pools keep it for three more hours. The list comes from this machine's own copy; its id must be the digest of its owners and the wave must be the largest one the fleet lists now, of at least 1,000 owners, else nothing is written. Without `--renew` it only looks. usage, from the checkout root, on the hub: bun renew-the-work-list.ts [--renew] */
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),build=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",kept=root+"/.cache/f/owner-pool-waves",renew=process.argv.includes("--renew"),clock=(ms:number)=>new Date(ms).toLocaleTimeString("de-CH");
const pool=await import(build+"🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts") as any,{graphFleetClientV1}=await import(build+"🪪️graph-state/🛰️exchange/🟦️.ts") as any,{graphFleetSettingsV1}=await import(build+"🪪️graph-state/🧶️nx/🟦️.ts") as any,{remoteCacheFetchV1}=await import(build+"🌐️remote-cache/🛰️fleet/🟦️.ts") as any;
const environment={...process.env} as Record<string,string|undefined>;for(const name of["SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_ACCESS","SEMIO_REMOTE_CACHE_INSTANCE","SEMIO_REMOTE_CACHE_TOKEN","SEMIO_FLEET_CACHE_ENDPOINT"])delete environment[name];
const settings=graphFleetSettingsV1(root,environment);if(settings===undefined||!settings.upload)throw Error("this machine may not publish to the fleet");
const client=graphFleetClientV1(settings,{fetch:remoteCacheFetchV1(environment,{root})}),life=pool.OWNER_POOL_POLICY_V1.manifestMaximumAgeMilliseconds as number;
const look=async()=>{const pointer=await pool.readOwnerPoolPointerV1(client);if(pointer==="fault")throw Error("the fleet cache did not answer");for(const wave of pointer?.waves??[])console.log("listed",wave.id.slice(0,12),wave.units,"owners, published",clock(wave.createdMs),"valid until",clock(wave.createdMs+life));return pointer?.waves??[];};
const waves=await look() as {id:string;createdMs:number;units:number}[];if(waves.length===0)throw Error("no wave is listed");
const names=readdirSync(kept),wave=[...waves].sort((a,b)=>b.units-a.units).find(row=>row.units>=1000&&names.includes(row.id.slice(0,16)));if(wave===undefined)throw Error("no listed wave lies on this machine");
const at=join(kept,wave.id.slice(0,16)),head=JSON.parse(readFileSync(join(at,"head.json"),"utf8")),units=JSON.parse(readFileSync(join(at,"units.json"),"utf8"));
if(head.id!==wave.id||pool.ownerPoolIdV1(head,units)!==wave.id)throw Error("the copy on this machine is not the listed wave");
console.log("copy holds the listed wave,",units.length,"owners, publisher",head.publisher);
if(!renew){console.log("only looked");process.exit(0);}
const started=Date.now(),stored=await pool.publishOwnerPoolV1({client,owner:head.publisher,manifest:{head:{...head,createdMs:started},session:readFileSync(join(at,"session.bin")),units},onRefused:(why:unknown)=>console.log("refused",JSON.stringify(why))});
console.log(stored?"renewed":"NOT renewed","in",((Date.now()-started)/1000).toFixed(1),"s");await look();process.exit(stored?0:1);
