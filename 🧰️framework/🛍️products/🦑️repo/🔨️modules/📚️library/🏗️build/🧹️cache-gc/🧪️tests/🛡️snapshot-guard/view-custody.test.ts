/** 🧷️ Contract: the cache collector never removes a generated Cargo workspace that a live process compiles from, however old its files are, and removes it once its users ended.
 * @see ../../../🦀️cargo-closure/🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";
import {holdMirrorV1,mirrorHeldV1} from "../../../🦀️cargo-closure/🟦️.ts";

test("a cargo workspace view older than its age limit survives while a live process uses it and goes once the user ended",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"view-ws-")),base=join(workspace,"w"),view=join(base,"0123456789"),marker=view+".complete",old=new Date(Date.now()-2*3600000),ended=2147483646;
 const declared=readCacheLedgerV1(policy),ledger={...declared,roots:{...declared.roots,native:{...declared.roots.native,directory:"."}}},area=ledger.areas.find(row=>row.id==="cargo-closure")!;
 const age=()=>{for(const path of [join(view,"Cargo.toml"),join(view,".semio-holders",process.pid+".lock","owner"),join(view,".semio-holders",ended+".lock","owner"),view,marker])if(existsSync(path))utimesSync(path,old,old);};
 const collect=()=>collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["cargo-closure"])},cacheRunnerPortsV1({signal:new AbortController().signal,progress:()=>{},exclusive:async()=>undefined}),{language:"en",write:()=>{}});
 try{
  expect(area.collect?.guard).toBe("snapshot");
  mkdirSync(view,{recursive:true});writeFileSync(join(view,"Cargo.toml"),"[workspace]\n");writeFileSync(marker,"0123456789");
  holdMirrorV1(view);age();await collect();
  expect([mirrorHeldV1(view),existsSync(join(view,"Cargo.toml"))]).toEqual([true,true]);
  rmSync(join(view,".semio-holders"),{recursive:true});mkdirSync(join(view,".semio-holders",ended+".lock"),{recursive:true});writeFileSync(join(view,".semio-holders",ended+".lock","owner"),String(ended));writeFileSync(marker,"0123456789");age();
  expect(mirrorHeldV1(view)).toBe(false);await collect();
  expect([existsSync(view),existsSync(marker)]).toEqual([false,false]);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
