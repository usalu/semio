/** ✍️ What `change begin … publish` promises: nothing leaves before publish, publish refuses a missing half, revert keeps both versions, and a forgotten change leaves at its deadline.
 * @see ../✍️change/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictedV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1,recoverGroupsV1} from "../🟦️.ts";
import {runChangeCommandV1,runChangeV1} from "../✍️change/🟦️.ts";
import type {CompileStateV1} from "../🚦️gate/🚪️release/🟦️.ts";
import {GUARD_SWITCH_PATH_V1} from "../🛡️guard/🎚️switch/🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-change-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const run=(root:string,words:string,agent="one",now=1000)=>runChangeV1({root,cwd:root,words:words.split(" "),language:"en",environment:{SEMIO_AGENT_ID:agent},now:()=>now});

test("files are held from begin until publish, which refuses a missing half",()=>{
 const root=temp();write(root,"a/i.ts","export const y=1;\n");
 expect(run(root,"begin a/i.ts").code).toBe(0);
 write(root,"a/i.ts",'import {x} from "./m.ts";\nexport const y=x;\n');
 const refused=run(root,"publish");
 expect([refused.code,refused.lines[0],conflictedV1(root,"a/i.ts")]).toEqual([1,"a/i.ts: missing a/m.ts.",true]);
 expect(run(root,"add a/m.ts").code).toBe(0);
 write(root,"a/m.ts","export const x=1;\n");
 expect([conflictedV1(root,"a/m.ts"),run(root,"publish").code,conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/m.ts")]).toEqual([true,0,false,false]);
 expect(readdirSync(join(root,".cache","f","hints"))).toHaveLength(1);
});

test("each agent has its own change and cannot take another's files",()=>{
 const root=temp();write(root,"a.ts","export {};\n");
 run(root,"begin a.ts","one");
 expect([run(root,"begin a.ts","two").code,run(root,"publish","two").code,run(root,"begin b.ts","one").code]).toEqual([2,2,2]);
 expect(run(root,"status","two").lines[0]).toContain("of one, open (-), 0 min old: a.ts");
});

test("revert puts the begin versions back and keeps what there was",()=>{
 const root=temp();write(root,"a.ts","before\n");
 run(root,"begin a.ts new.ts");write(root,"a.ts","after\n");write(root,"new.ts","new\n");
 const done=run(root,"revert"),folder=done.lines[0]!.split("kept in ")[1]!.slice(0,-1);
 expect([readFileSync(join(root,"a.ts"),"utf8"),existsSync(join(root,"new.ts")),readFileSync(join(root,folder,"a.ts"),"utf8"),readFileSync(join(root,folder,"new.ts"),"utf8")]).toEqual(["before\n",false,"after\n","new\n"]);
 expect(conflictedV1(root,"a.ts")).toBe(false);
});

test("a change nobody ends leaves at its deadline and not earlier",()=>{
 const root=temp();write(root,"a.ts","x\n");
 run(root,"begin a.ts");
 expect(recoverGroupsV1(root,{now:()=>600_000,check:()=>[]})).toEqual([]);
 expect(recoverGroupsV1(root,{now:()=>1000+900_000})).toEqual([]);
 expect(recoverGroupsV1(root,{now:()=>1000+900_000,check:()=>[]}).map(row=>row.action)).toEqual(["finished"]);
 expect([conflictedV1(root,"a.ts"),readFileSync(join(root,"a.ts"),"utf8")]).toEqual([false,"x\n"]);
});

test("an incomplete change stays past its deadline and leaves only by hand with a reason",()=>{
 const root=temp();write(root,"a/i.ts","export const y=1;\n");
 run(root,"begin a/i.ts");write(root,"a/i.ts",'import "./m.ts";\n');
 const late=1000+3_600_000;
 expect(run(root,"status","two",late).lines[0]).toContain("held (missing a/m.ts)");
 expect([conflictedV1(root,"a/i.ts"),run(root,"release","one",late).code,run(root,"release","two",late).code]).toEqual([true,2,2]);
 const done=runChangeV1({root,cwd:root,words:["release"],reason:"half on purpose",language:"de",environment:{SEMIO_AGENT_ID:"one"},now:()=>late});
 expect([done.code,done.lines[0]?.includes("half on purpose"),conflictedV1(root,"a/i.ts")]).toEqual([0,true,false]);
 expect(run(root,"status","one",late).lines.at(-1)).toContain("1 by hand");
});

/** 🎬️ A set of two files on a machine in the given mode, published while the gate answers `state`; `during` runs while it compiles, `theirs` names the texts another machine wrote. */
async function published(mode:string,state:CompileStateV1,during:(root:string)=>void=()=>{},theirs:readonly string[]=[]){
 const root=temp(),asked:(readonly string[])[]=[];let answered=false;
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode,machines:["*"]}));write(root,"a/i.ts","export const y=1;\n");
 run(root,"begin a/i.ts a/m.ts");
 write(root,"a/i.ts",'import {x} from "./m.ts";\nexport const y=x;\n');write(root,"a/m.ts","export const x=1;\n");
 const pending:CompileStateV1={state:"pending",reason:"pending",problems:[]},look=():CompileStateV1=>answered?state:pending;
 const compile={peek:look,known:look,settle:async(members:readonly string[])=>{asked.push(members);during(root);answered=true;return state;},changed:()=>{},stop:()=>{}};
 const digest=(text:string):string=>new Bun.CryptoHasher("sha256").update(text).digest("hex"),received=(_:string,sha256:string):boolean=>theirs.some(text=>digest(text)===sha256);
 const done=await runChangeCommandV1({root,cwd:root,words:["publish"],language:"en",environment:{SEMIO_AGENT_ID:"one"},now:()=>2000,journal:{refresh:async()=>{},received,compile}});
 return{root,done,asked,held:conflictedV1(root,"a/i.ts")||conflictedV1(root,"a/m.ts"),last:groupEventsV1(root).at(-1)!};
}

for(const mode of["asked","hold"])test(`with the switch ${mode} a set leaves whole after its compile passed`,async()=>{
 const found=await published(mode,{state:"passed",reason:"passed",problems:[]});
 expect([found.done.code,found.asked,found.held,found.last.event,found.last.how]).toEqual([0,[["a/i.ts","a/m.ts"]],false,"group-released","passed"]);
});

test("a set that does not compile stays whole and names the file and the error",async()=>{
 const found=await published("asked",{state:"red",reason:"red",problems:[{path:"a/m.ts",reason:"compile:TS2322: no"}]});
 expect([found.done.code,found.done.lines[0]!.includes("a/m.ts")&&found.done.lines[0]!.includes("TS2322: no"),conflictedV1(found.root,"a/i.ts"),conflictedV1(found.root,"a/m.ts"),openGroupsV1(groupEventsV1(found.root))[0]?.held]).toEqual([1,true,true,true,"compile"]);
});

test("an arriving version that replaces a member while the set compiles holds the set, and the own text is kept",async()=>{
 const found=await published("asked",{state:"passed",reason:"passed",problems:[]},root=>write(root,"a/m.ts","export const x=2;\n"),["export const x=2;\n"]);
 const kept=(readdirSync(join(found.root,".cache","f","groups"),{recursive:true}) as string[]).map(name=>join(found.root,".cache","f","groups",name)).some(file=>{try{return readFileSync(file,"utf8")==="export const x=1;\n";}catch{return false;}});
 expect([found.done.code,found.done.lines[0]!.includes("a/m.ts"),found.held,openGroupsV1(groupEventsV1(found.root))[0]?.held,kept]).toEqual([1,true,true,"base-moved",true]);
});

test("`begin` promises a compile only where one is made, and the usage names a page that exists",()=>{
 const begun=(mode:string):string=>{
  const root=temp(),unused=async():Promise<never>=>{throw new Error("unused");},open:CompileStateV1={state:"pending",reason:"pending",problems:[]};
  write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode,machines:["*"]}));
  return runChangeV1({root,cwd:root,words:["begin","a/i.ts"],language:"en",environment:{SEMIO_AGENT_ID:"one"},now:()=>1000,journal:{refresh:async()=>{},received:()=>false,compile:{peek:()=>open,known:()=>open,settle:unused,changed:()=>{},stop:()=>{}}}}).lines[0]!;
 };
 expect([begun("asked").includes("compiled"),begun("off").includes("compiled")]).toEqual([true,false]);
 const usage=run(temp(),"").lines[0]!;
 expect(existsSync(join(import.meta.dir,"../../../../../../..",usage.slice(usage.indexOf("🧰️"))))).toBe(true);
});

test("while the switch is off nothing is asked and the set leaves as before",async()=>{
 const found=await published("off",{state:"red",reason:"red",problems:[]});
 expect([found.done.code,found.asked,found.held,found.last.how]).toEqual([0,[],false,"unchecked"]);
});
