import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {stagePlanSyncV1,stageRecordV1,writeStageSyncManifestV1,type StageSyncJournalV1} from "../../🔁️change-sync/🟦️.ts";
import schema from "../../🔁️change-sync/🧬️schema/🔣️.json" with {type:"json"};
import {stageRunReasonV1} from "../../📖️texts/🟦️.ts";
import {stagePoolUnfinishedV1} from "../🟦️.ts";
import {CHANGE_JOURNAL_POLICY_V1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import {LAND_REFRESH_POLICY_V1,landCloseRecordV1} from "../../../🪟️overlay/🔄️refresh/🟦️.ts";

const stamp={epoch:"0123456789abcdef",seq:5},record={version:1 as const,...stamp,at:900,roots:[],staged:[]},marker={version:1,files:1,folders:1,...stamp,at:900};
const journal=(since:()=>Promise<unknown>):StageSyncJournalV1=>({excluder:()=>()=>false,cursor:async()=>stamp,since}) as never;
const quiet=journal(async()=>({exact:true,cursor:stamp,rows:[]}));

test("every reason of a full walk is produced by its own situation and reported as itself, in English and German",async()=>{
 const root=mkdtempSync(join(tmpdir(),"walk-reasons-")),live=join(root,"live"),overlay=join(root,"pool-0"),file=overlay+".sync.json",mark=join(overlay,".land-overlay"),produced=new Set<string>();
 try{
  mkdirSync(join(live,"✏️s"),{recursive:true});
  const reset=()=>{for(const path of [overlay,overlay+".real",file,file+".why"])rmSync(path,{recursive:true,force:true});mkdirSync(join(overlay,"✏️s"),{recursive:true});writeStageSyncManifestV1(file,record);writeFileSync(mark,JSON.stringify(marker));};
  const plan=async(expected:string,input:Partial<Parameters<typeof stagePlanSyncV1>[0]>={})=>{
   const result=await stagePlanSyncV1({manifest:file,journal:quiet,warm:true,resync:false,names:[],walked:[],now:()=>1000,render:code=>code,...input});
   expect([expected,result.mode==="full"?result.reason:result.mode]).toEqual([expected,expected]);produced.add(expected);
  };
  const unfinished=(expected:string,break_:()=>void)=>{reset();break_();expect([expected,stagePoolUnfinishedV1(live,overlay,["✏️s"],".real")]).toEqual([expected,expected]);produced.add(expected);};
  reset();expect(stagePoolUnfinishedV1(live,overlay,["✏️s"],".real")).toBeUndefined();
  await plan("disabled",{journal:null});
  await plan("cold",{warm:false});
  await plan("forced",{resync:true});
  await plan("aged",{now:()=>900+6*3600*1000+1});
  await plan("unreachable",{journal:journal(async()=>{throw new Error("deaf");})});
  await plan("root",{journal:journal(async()=>({exact:true,cursor:stamp,rows:[["r",1,""]]}))});
  for(const code of Object.keys(CHANGE_JOURNAL_POLICY_V1.texts.en!).filter(code=>code!=="disabled"))await plan(code,{journal:journal(async()=>({exact:false,reason:code}))});
  rmSync(file);await plan("record-missing");
  writeFileSync(file,"{torn");await plan("record-unreadable");
  writeFileSync(file,JSON.stringify({...record,version:2}));await plan("record-version");
  writeStageSyncManifestV1(file,{...record,epoch:"0".repeat(16)});await plan("no-cursor");
  writeStageSyncManifestV1(file,undefined,"record-open");await plan("record-open");
  writeStageSyncManifestV1(file,undefined,"listing-failed");await plan("listing-failed");
  writeStageSyncManifestV1(file,record);
  landCloseRecordV1(file,{...record,open:true},Array.from({length:LAND_REFRESH_POLICY_V1.maximumDirtyPaths+1},(_,index)=>String(index)),{text:key=>key,notice:()=>{}});
  await plan("gate-writes");
  unfinished("cold",()=>rmSync(overlay,{recursive:true}));
  unfinished("killed-mirror",()=>mkdirSync(overlay+".real"));
  unfinished("marker-missing",()=>rmSync(mark));
  unfinished("marker-unreadable",()=>writeFileSync(mark,"1\n{"));
  unfinished("marker-version",()=>writeFileSync(mark,JSON.stringify({...marker,version:2})));
  unfinished("record-missing",()=>rmSync(file));
  unfinished("record-unreadable",()=>writeFileSync(file,"{torn"));
  unfinished("record-version",()=>writeFileSync(file,JSON.stringify({...record,version:2})));
  unfinished("record-open",()=>writeStageSyncManifestV1(file,{...record,open:true}));
  unfinished("marker-record",()=>writeStageSyncManifestV1(file,{...record,seq:6}));
  unfinished("folder-missing",()=>rmSync(join(overlay,"✏️s"),{recursive:true}));
  unfinished("gate-writes",()=>{writeStageSyncManifestV1(file,undefined,"gate-writes");});
  expect(stageRecordV1(file).reason).toBe("gate-writes");
  const codes=schema.definitions.WalkReason.enum;
  expect([...produced].sort()).toEqual([...codes].sort());
  for(const language of ["en","de"] as const){
   const lines=codes.map(code=>stageRunReasonV1(language,code,"x"));
   expect(new Set(lines).size).toBe(codes.length);
   for(const [index,line] of lines.entries())expect(line).not.toBe(stageRunReasonV1(language,"no-such-code","x").replace("no-such-code",codes[index]!));
  }
  expect(stageRunReasonV1("en","disabled")).toContain("SEMIO_REPO_CHANGES=on");
 }finally{rmSync(root,{recursive:true,force:true});}
});
