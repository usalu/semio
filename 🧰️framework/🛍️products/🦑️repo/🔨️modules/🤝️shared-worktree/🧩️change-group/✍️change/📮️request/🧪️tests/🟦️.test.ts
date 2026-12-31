/** 📮️ A named set whose compile has no answer yet stays, is tried again and its author hears of it; it never leaves unchecked by time.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictedV1} from "../../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1} from "../../../🟦️.ts";
import {compileGateV1,type CompileGateV1,type CompileStateV1} from "../../../🚦️gate/🚪️release/🟦️.ts";
import {GATE_POLICY_V1,type GatePortsV1} from "../../../🚦️gate/🟦️.ts";
import {GUARD_SWITCH_PATH_V1} from "../../../🛡️guard/🎚️switch/🟦️.ts";
import {runChangeCommandV1,runChangeV1} from "../../🟦️.ts";
import {changesDueV1,readChangeWishV1,retryChangeV1,runChangeWishesV1,writeChangeWishV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const gateOf=(answer:()=>CompileStateV1):CompileGateV1=>({peek:answer,known:answer,settle:async()=>answer(),changed:()=>{},stop:()=>{}});
const pending:CompileStateV1={state:"pending",reason:"uncheckedNoWorker",problems:[]};

/** 🧪️ A set of one author that has been begun and edited, with the state the gate answers now. */
function begun(){
 const root=mkdtempSync(join(tmpdir(),"change-wish-"));scratch.push(root);
 const at={now:1000,state:pending as CompileStateV1},told:[string,string][]=[],environment={SEMIO_AGENT_ID:"one"};
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"asked",machines:["*"]}));write(root,"a.ts","export {};\n");
 runChangeV1({root,cwd:root,words:["begin","a.ts"],language:"en",environment,now:()=>at.now});
 write(root,"a.ts","export const a=1;\n");
 const publish=()=>runChangeCommandV1({root,cwd:root,words:["publish"],language:"en",environment,now:()=>at.now,journal:{refresh:async()=>{},received:()=>false,compile:gateOf(()=>at.state)}});
 const id=openGroupsV1(groupEventsV1(root))[0]!.group;
 return{root,at,told,publish,id,look:()=>retryChangeV1(root,id,{publish,tell:async(author,text)=>{told.push([author,text.en]);return true;},now:()=>at.now})};
}

test("without an answer the set stays, the wish is kept as the schema says and the author is told once after the wait",async()=>{
 const set=begun(),done=await set.publish(),wish=readChangeWishV1(set.root,set.id);
 expect([done.code,done.lines.at(-1)!.includes("tried again"),conflictedV1(set.root,"a.ts"),new Ajv({strict:false}).compile(schema)(wish)]).toEqual([1,true,true,true]);
 for(const now of[2000,1000+GATE_POLICY_V1.deadlineMs,1000+100*GATE_POLICY_V1.deadlineMs]){set.at.now=now;await set.look();}
 expect([set.told.map(([author,text])=>[author,text.includes("waited 10 minutes")]),conflictedV1(set.root,"a.ts"),groupEventsV1(set.root).some(event=>event.event==="group-released")]).toEqual([[["one",true]],true,false]);
});

test("a later look lets the set leave as passed, and tells its author",async()=>{
 const set=begun();await set.publish();set.at.state={state:"passed",reason:"passed",problems:[]};await set.look();
 expect([conflictedV1(set.root,"a.ts"),groupEventsV1(set.root).at(-1)!.how,set.told[0]![1].includes("left whole"),readChangeWishV1(set.root,set.id)]).toEqual([false,"passed",true,undefined]);
});

test("a later red answer keeps the set, names file and error and is not tried again",async()=>{
 const set=begun();await set.publish();set.at.state={state:"red",reason:"red",problems:[{path:"a.ts",reason:"compile:TS2322: no"}]};await set.look();
 expect([conflictedV1(set.root,"a.ts"),set.told.length,set.told[0]![1].includes("a.ts")&&set.told[0]![1].includes("TS2322: no"),readChangeWishV1(set.root,set.id),changesDueV1(set.root,2000)]).toEqual([true,1,true,undefined,[]]);
});

test("an edit after publish ends the trying instead of sending what nobody asked for",async()=>{
 const set=begun();await set.publish();write(set.root,"a.ts","export const a=\n");set.at.state={state:"passed",reason:"passed",problems:[]};await set.look();
 expect([conflictedV1(set.root,"a.ts"),set.told[0]![1].includes("edited after"),readChangeWishV1(set.root,set.id)]).toEqual([true,true,undefined]);
});

test("due are a wish whose process is gone and, after the notice time, a set nobody published",async()=>{
 const set=begun(),due=(now:number,alive=false)=>changesDueV1(set.root,now,()=>alive).map(group=>group.group);
 expect([due(1000),due(1000+900_000)]).toEqual([[],[set.id]]);
 set.at.now=1000+900_000;await set.look();
 expect([set.told[0]![1].includes("without `publish`"),due(1000+900_001)]).toEqual([true,[]]);
 await set.publish();
 expect([due(2000,true),due(2000)]).toEqual([[],[set.id]]);
});

test("the resident part looks at what is due and ends with the mode",async()=>{
 const set=begun();await set.publish();writeChangeWishV1(set.root,set.id,{...readChangeWishV1(set.root,set.id)!,pid:2_147_483_000});
 const looked:string[]=[];
 await runChangeWishesV1(set.root,AbortSignal.timeout(5000),()=>{},async group=>{looked.push(group);write(set.root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"off",machines:[]}));},10);
 expect(looked).toEqual([set.id]);
});

test("a gate that insists never answers `unchecked`: it names the cause and asks again after the pause",async()=>{
 const root=mkdtempSync(join(tmpdir(),"change-wish-"));scratch.push(root);write(root,"a.ts","export {};\n");
 let now=0,runs=0;
 const ports=():GatePortsV1=>({now:()=>now,sleep:async milliseconds=>{now+=milliseconds;await Bun.sleep(0);},hash:()=>"1",plan:async()=>({importers:{},owners:{},crates:[]}),run:async()=>{runs++;return{kind:"none",cause:"no-worker",reason:"none idle"};},greenBefore:async()=>({kind:"none",cause:"no-worker",reason:"none idle"})});
 const gate=compileGateV1(root,ports,()=>now,true),first=await gate.settle(["a.ts"]),before=runs;
 now+=GATE_POLICY_V1.retryMs;const second=await gate.settle(["a.ts"]);gate.stop();
 expect([first.state,first.reason,second.state,runs>before]).toEqual(["pending","uncheckedNoWorker","pending",true]);
 expect(existsSync(join(root,".cache"))).toBe(false);
});

