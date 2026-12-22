import {readHostTextV1,readLinuxChargesV1,treePidsV1} from "../🟦️.ts";
import {systemDarwinFootprintPortV1} from "../../🍏️native-footprint/🟦️.ts";
import {readHostProcessRowsV1,type HostProcessRowV1} from "../../🧺️unmanaged/🟦️.ts";

async function cargoFootprintsV1(rows:readonly HostProcessRowV1[]):Promise<ReadonlyMap<number,number>>{
 if(process.platform==="linux"){
  const charges=await readLinuxChargesV1(rows.map(row=>row.pid),readHostTextV1);
  return new Map([...charges].map(([pid,charge])=>[pid,(charge.resident+(charge.swapped??0))*1024]));
 }
 const darwin=systemDarwinFootprintPortV1();
 const footprints=new Map<number,number>();
 for(const row of rows){
  const bytes=darwin?.footprint(row.pid)??(row.footprintKilobytes===undefined?undefined:row.footprintKilobytes*1024);
  if(bytes!==undefined)footprints.set(row.pid,bytes);
 }
 return footprints;
}

/** 🧮️ Prices the build process and its children by physical footprint, with per-process RSS fallback, excluding the rustc processes the broker already samples. The scheduler and any separate linker still count here. */
export function createCargoOverheadSamplerV1(root=process.pid,read:()=>Promise<readonly HostProcessRowV1[]>=readHostProcessRowsV1,processRss=process.memoryUsage.rss,footprints=cargoFootprintsV1){
 let lastOwnerRss=0,lastChildBytes=0;
 return async (schedulerPids:readonly number[]):Promise<number>=>{
  const rows=await Promise.resolve().then(read).catch(()=>[]);
  const byPid=new Map(rows.map(row=>[row.pid,row])),owner=byPid.get(root);
  if(!owner)return Math.max(processRss(),lastOwnerRss)+lastChildBytes;
  lastOwnerRss=owner.kilobytes*1024;
  const schedulers=new Set(schedulerPids),members=treePidsV1(rows.map(row=>({pid:row.pid,parent:row.ppid})),root);
  const children=members.flatMap(pid=>{const row=byPid.get(pid)!;return pid!==root&&!schedulers.has(row.ppid)?[row]:[];});
  const measured=await footprints([owner,...children]).catch(()=>new Map<number,number>());
  lastChildBytes=children.reduce((total,row)=>total+(measured.get(row.pid)??row.kilobytes*1024),0);
  return (measured.get(root)??Math.max(processRss(),lastOwnerRss))+lastChildBytes;
 };
}
