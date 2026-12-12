/** 🧷️ Contract: a source snapshot root declares its live origin in the receipt beside its lane folder; a command started inside it (the compile health round, an operator) is bound to that origin, so root, machine state and tool partitions are the live checkout's and never the snapshot folder's own `.cache`. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotAdoptOriginV1,snapshotHeldViewV1,snapshotOriginOfRootV1,snapshotReceiptFileOfLaneV1,snapshotReceiptFileV1,snapshotRootOfEnvironmentV1,snapshotViewBindingV1,snapshotViewEnvironmentV1} from "../🟨️.mjs";
import policy from "../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const oracle=JSON.parse(spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {origins:({digest:string;liveRoot:string;snapshotRoot:string;receiptFile:string}|null)[];bindings:Record<string,string>[]};
const text=(row:{receipt:unknown})=>typeof row.receipt==="string"?row.receipt:JSON.stringify(row.receipt);

fixture.origins.forEach((row,index)=>test(row.name+", equal to the pathlib oracle",()=>{
 const found=snapshotOriginOfRootV1(row.root,file=>{if(row.receipt===null||file!==snapshotReceiptFileV1(row.root))throw Error("ENOENT");return text(row);});
 expect(found===undefined?null:{...found}).toEqual(oracle.origins[index]!);
}));

fixture.bindings.forEach((row,index)=>test(row.name+", equal to the pathlib oracle",()=>{
 expect({...snapshotViewBindingV1(row.view,row.environment)}).toEqual(oracle.bindings[index]!);
 const merged=snapshotViewEnvironmentV1(row.view,{...row.environment,KEEP:"1"});
 expect(merged.KEEP).toBe("1");expect(merged[policy.environment.marker]).toBe(row.view.digest);
}));

const scratch=(run:(directory:string)=>void):void=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"origin-")));try{run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const digest="sha256:"+"b".repeat(64);

test("a held view writes the receipt that the root of the lane reads back as its origin, and a command started there adopts it before it declares its state",()=>scratch(directory=>{
 const base=join(directory,"s"),lane=join(base,"compile-health"),live=join(directory,"live");
 mkdirSync(lane,{recursive:true});mkdirSync(live);
 const held=snapshotHeldViewV1({digest,liveRoot:live,snapshotRoot:lane,mode:"root"},base,"compile-health",{});
 expect(held.root).toBe(lane);expect(held.digest).toBe(digest);
 expect(JSON.parse(readFileSync(snapshotReceiptFileOfLaneV1(base,"compile-health"),"utf8")).liveRoot).toBe(live);
 expect(held.environment[policy.environment.liveRoot]).toBe(live);
 const environment:Record<string,string|undefined>={};
 const view=snapshotAdoptOriginV1(lane,environment);
 expect(view?.liveRoot).toBe(live);
 expect(environment.SEMIO_MACHINE_STATE_DIRECTORY).toBe(join(live,".cache"));
 expect(environment.SEMIO_WORKSPACE_ROOT).toBe(lane);
 expect(environment[policy.environment.marker]).toBe(digest);
}));

test("a live checkout, a command that is bound already and a digest receipt are left alone",()=>scratch(directory=>{
 const base=join(directory,"s"),lane=join(base,"lane"),live=join(directory,"live");
 mkdirSync(lane,{recursive:true});mkdirSync(live);
 const environment:Record<string,string|undefined>={};
 expect(snapshotAdoptOriginV1(live,environment)).toBeUndefined();expect(environment).toEqual({});
 writeFileSync(snapshotReceiptFileOfLaneV1(base,"lane"),JSON.stringify({version:1,digest,liveRoot:live,snapshotRoot:lane,mode:"root"}));
 const bound:Record<string,string|undefined>={[policy.environment.liveRoot]:"/elsewhere"};
 expect(snapshotAdoptOriginV1(lane,bound)).toBeUndefined();expect(bound).toEqual({[policy.environment.liveRoot]:"/elsewhere"});
 expect(()=>snapshotHeldViewV1({digest,liveRoot:live,snapshotRoot:lane,mode:"digest"},base,"lane")).toThrow();
}));

test("the snapshot a command stands in is named by the receipt of its environment, whatever its own workspace variable says",()=>scratch(directory=>{
 const base=join(directory,"s"),lane=join(base,"lane"),live=join(directory,"live");
 mkdirSync(lane,{recursive:true});mkdirSync(live);
 const held=snapshotHeldViewV1({digest,liveRoot:live,snapshotRoot:lane,mode:"root"},base,"lane",{});
 const receipt=held.environment[policy.environment.receipt]!;
 expect(snapshotRootOfEnvironmentV1({[policy.environment.receipt]:receipt,SEMIO_WORKSPACE_ROOT:live})).toBe(lane);
 expect(snapshotRootOfEnvironmentV1({SEMIO_WORKSPACE_ROOT:live})).toBeUndefined();
 expect(snapshotRootOfEnvironmentV1({[policy.environment.receipt]:join(directory,"missing.json")})).toBeUndefined();
 expect(snapshotRootOfEnvironmentV1({[policy.environment.receipt]:"relative.json"})).toBeUndefined();
}));
