import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const R=process.argv[2]!,count=Number(process.argv[3]??60000),{RemoteCacheStoreV1}=await import(`${R}/💾️store/🟦️.ts`);
const dir=mkdtempSync(join(tmpdir(),"rcache-restart-load-")),root=join(dir,"v1");
for(let at=0;at<count;at++){const key=createHash("sha256").update(String(at)).digest("hex"),folder=join(root,"main","cas",key.slice(0,2));mkdirSync(folder,{recursive:true});writeFileSync(join(folder,key),"x".repeat(64));}
const base={directory:dir,maximumBytes:2**33,maximumEntryBytes:2**24,maximumAgeMilliseconds:0,startupScan:"await" as const};
const run=async(label:string,extra:object)=>{const began=performance.now(),store=await RemoteCacheStoreV1.open({...base,...extra}),opened=performance.now()-began,entries=store.usage().entries,closing=performance.now();await store.close();console.log(JSON.stringify({label,entries,openMilliseconds:Math.round(opened),closeMilliseconds:Math.round(performance.now()-closing)}));};
await run("full scan, snapshot off",{snapshotMilliseconds:0});
await run("first start with snapshot (full scan, writes at close)",{});
await run("restart from snapshot",{});
await run("restart from snapshot again",{});
rmSync(dir,{recursive:true,force:true});
