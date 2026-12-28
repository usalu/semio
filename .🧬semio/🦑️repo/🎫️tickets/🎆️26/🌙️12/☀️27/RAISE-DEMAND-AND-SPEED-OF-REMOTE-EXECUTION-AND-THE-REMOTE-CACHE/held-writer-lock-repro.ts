/** 🏘️ Law: the folders of checkouts below `~/.l` are cleared of the old stage overlays the tool made and marked, and of nothing a person put beside them, by the `land-overlays` recovery writer and by the cache collector alike.
 * Every root of the ledger used here lies in a temporary folder; the home reaches the writer through its context.
 * @see ../../🔌️real/🟦️.ts, ../../../../🧹️cache-gc/🏃️runner/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json";
import {CACHE_ROOT_IDS_V1,cacheRootDirectoryV1,readCacheLedgerV1} from "../../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1} from "../../../../🧹️cache-gc/🏃️runner/🟦️.ts";
import {stageOverlayNameV1} from "../../../../🚉️land/🎭️stage-run/🟦️.ts";
import {landOverlayMarkerV1} from "../../../../🚉️land/🪟️overlay/🟦️.ts";
import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";

const DAY=86400000,now=Date.now(),workspace=realpathSync(mkdtempSync(join(tmpdir(),"ours-go-"))),home=join(workspace,"h"),cache=join(home,".l");
afterAll(()=>rmSync(workspace,{recursive:true,force:true}));
const{strays:_,...loose}=structuredClone(policy),ledger=readCacheLedgerV1({...loose,roots:{...structuredClone(policy.roots),repository:{...policy.roots.repository,directory:"r/cache"},native:{...policy.roots.native,directory:".cache"},rust:{...policy.roots.rust,directory:".r"},host:{...policy.roots.host,directory:"h/.l"}},areas:policy.areas.filter(area=>area.root==="host"),retirements:[],needs:[]});

const age=(path:string,days:number)=>{const at=(now-days*DAY)/1000;utimesSync(path,at,at);};
const folder=(path:string,days:number):string=>{mkdirSync(path,{recursive:true});writeFileSync(join(path,"file"),"x".repeat(64));age(join(path,"file"),days);age(path,days);return path;};
/** 🎭️ A stage overlay as the tool leaves it: the clone marker inside, the writer lock beside it. */
const ours=(base:string,name:string,days:number):string=>{const path=folder(join(base,name),days);writeFileSync(join(path,landOverlayMarkerV1),"");age(join(path,landOverlayMarkerV1),days);age(path,days);writeFileSync(path+".lock","");age(path+".lock",days);return path;};

test("old stage folders of the tool go; the two newest, the held one and what a person put there stay",async()=>{
 for(const root of CACHE_ROOT_IDS_V1.filter(id=>id in ledger.roots))expect(cacheRootDirectoryV1(workspace,ledger,root).startsWith(workspace),root).toBe(true);
 const base=join(cache,"aaaa"),stage=(lane:string,days:number)=>ours(base,stageOverlayNameV1("/made/up/"+lane,lane),days);
 const old=[4,5,6,7,8].map(days=>stage("old"+days,days)),fresh=stage("fresh",0),held=stage("held",30);
 const mine=folder(join(base,"notes"),365),pool=ours(base,"pool-0",30),trash=ours(base,"trash-st-gone-0123456789ab-abcdef",30);
 const only=folder(join(cache,"bbbb","notes"),365);age(join(cache,"bbbb"),365);
 const outside=folder(join(cache,"keepsake"),365);
 const lock=preparePersistentPhysicalLockV1(held+".lock");expect(lock.tryLock("exclusive")).toBe(true);
 const out:string[]=[],state=()=>Object.fromEntries(Object.entries({...Object.fromEntries(old.map((path,index)=>["old"+(index+4),path])),fresh,held,mine,pool,trash,only,outside}).map(([key,path])=>[key,existsSync(path)]));
 try{
  const writer=realDiskWritersV1({workspace,home,tmp:join(workspace,"t"),uid:501,environment:{},now:()=>now,alive:()=>false,dryRun:false}).find(item=>item.row.id==="land-overlays")!;
  expect(writer.root).toBe(cache);
  await writer.collect!({needBytes:1});
  console.log("after land-overlays",JSON.stringify(state()));
  await collectCacheV1(workspace,ledger,{dryRun:false},cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>now,progress:async()=>{},exclusive:async()=>({release:()=>{}}),mountPoints:async()=>[]}),{language:"en",write:line=>{out.push(line);}});
 }finally{lock.close();}
 console.log("after collect",JSON.stringify(state()),"\n"+out.join("\n"));
 const after=state();
 expect([after.old5,after.old6,after.old7,after.old8]).toEqual([false,false,false,false]);
 expect([after.old4,after.fresh,after.mine,after.pool,after.trash,after.only]).toEqual([true,true,true,true,true,true]);
 expect(after.outside||out.some(line=>line.includes("keepsake")),"the unknown folder directly in .l is kept or named").toBe(true);
 expect(after.held,"a stage whose writer lock is held").toBe(true);
});
