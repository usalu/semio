/** 🧰️ The tool check in the release path of closed sets: the shared vectors (played again by Python), the guard, `change publish` and the ports of this machine, with a fake check and injected clocks.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {conflictedV1} from "../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,groupHashV1,openGroupsV1,recoverGroupsV1,releaseGroupV1} from "../../🟦️.ts";
import {guardStateV1,guardTurnV1,type GuardTurnOptionsV1} from "../../🛡️guard/🟦️.ts";
import {runChangeCommandV1} from "../../✍️change/🟦️.ts";
import {guardPortsV1,toolGatePortsV1} from "../../🔌️adapters/🟦️.ts";
import {toolGateV1,type ToolProblemV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import vectors from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"tool-gate-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const turn=(root:string,state:ReturnType<typeof guardStateV1>,changed:readonly string[],ms:number,more:GuardTurnOptionsV1={})=>guardTurnV1(root,state,changed,typescriptFactsV1,{now:()=>ms,holds:true,...more});
const events=(notices:readonly {event:string}[])=>notices.map(notice=>notice.event);
const sleep=()=>new Promise(done=>setTimeout(done,0));

test("the gate vectors match the schema and the Python reading of them",()=>{
 expect(new Ajv({strict:false}).compile({$ref:"#/definitions/Vectors",definitions:schema.definitions})(vectors)).toBe(true);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of vectors.cases)test(row.name,async()=>{
 const root=temp(),clock={ms:0};
 let checks=0,answer:(typeof row.steps)[number]["answer"];
 const tools=toolGateV1(root,{reaches:path=>path.startsWith("tool/"),check:async()=>{checks++;if(answer==="broken")throw new Error("broken");return answer as unknown as ToolProblemV1[];}},{now:()=>clock.ms,retryMs:vectors.retryMs});
 for(const step of row.steps){
  for(const[path,text]of Object.entries((step.files??{}) as Record<string,string>))write(root,path,text);
  clock.ms=step.atMs;answer=step.answer;
  const first=tools.peek(row.members).state;
  await sleep();
  expect([first,tools.known(row.members).state,checks]).toEqual(step.expected as never);
 }
});

test("a check whose content is gone is cancelled",async()=>{
 const root=temp(),signals:AbortSignal[]=[];
 const tools=toolGateV1(root,{reaches:()=>true,check:(_,signal)=>{signals.push(signal);return new Promise(()=>{});}});
 write(root,"a.ts","one\n");tools.peek(["a.ts"]);await sleep();
 write(root,"a.ts","two\n");tools.peek(["a.ts"]);await sleep();
 expect([signals.length,signals[0]!.aborted,signals[1]!.aborted]).toEqual([2,true,false]);
 tools.stop();
 expect(signals[1]!.aborted).toBe(true);
});

const gate=(root:string,check:(members:readonly string[])=>Promise<readonly ToolProblemV1[]>,clock:{ms:number})=>toolGateV1(root,{reaches:path=>path.startsWith("tool/"),check},{now:()=>clock.ms,retryMs:60_000});
const red:ToolProblemV1={path:"tool/a.ts",target:"tool/b.ts",reason:"tool:missing-export tool/b.ts <- tool/a.ts"};

test("a set the tools reach leaves only when the tool check passed it, and is checked once per content",async()=>{
 const root=temp(),state=guardStateV1(),clock={ms:1000},asked:string[][]=[];
 let finish=(_:readonly ToolProblemV1[]):void=>{};
 const tools=gate(root,members=>{asked.push([...members]);return new Promise(done=>{finish=done;});},clock);
 write(root,"tool/a.ts","export {};\n");write(root,"other.ts","export {};\n");
 turn(root,state,["tool/a.ts","other.ts"],1000,{tools});
 expect(recoverGroupsV1(root,{now:()=>2000,alive:()=>false}).map(row=>row.action)).toEqual(["finished"]);
 expect([conflictedV1(root,"tool/a.ts"),conflictedV1(root,"other.ts")]).toEqual([true,false]);
 turn(root,state,[],4000,{tools});turn(root,state,[],20_000,{tools});await sleep();
 expect([conflictedV1(root,"tool/a.ts"),asked]).toEqual([true,[["tool/a.ts"]]]);
 finish([]);await sleep();state.dirty=true;
 turn(root,state,[],21_000,{tools});
 expect([conflictedV1(root,"tool/a.ts"),asked.length]).toEqual([false,1]);
});

test("a red tool check holds however long it takes and only a release by hand passes it",async()=>{
 const root=temp(),state=guardStateV1(),clock={ms:1000},tools=gate(root,async()=>[red],clock);
 write(root,"tool/a.ts",'import {x} from "./b.ts";\n');write(root,"tool/b.ts","export const x=1;\n");
 turn(root,state,["tool/a.ts"],1000,{tools});turn(root,state,[],4000,{tools});await sleep();state.dirty=true;
 expect(events(turn(root,state,[],5000,{tools}))).toEqual(["held"]);
 turn(root,state,[],90_000_000,{tools});
 recoverGroupsV1(root,{now:()=>90_000_000,alive:()=>false,check:()=>[]});
 const[set]=openGroupsV1(groupEventsV1(root));
 expect([set!.held,conflictedV1(root,"tool/a.ts")]).toEqual(["tool",true]);
 for(const how of ["passed","unchecked"] as const)expect(()=>releaseGroupV1(root,set!,"group-released",{how})).toThrow();
 releaseGroupV1(root,set!,"group-released",{how:"by-hand",reason:"test"});
 expect(conflictedV1(root,"tool/a.ts")).toBe(false);
});

test("a check that cannot run holds with its own reason and is tried again",async()=>{
 const root=temp(),state=guardStateV1(),clock={ms:1000};
 let broken=true;
 const tools=gate(root,async()=>{if(broken)throw new Error("no builder");return[];},clock);
 write(root,"tool/a.ts","export {};\n");
 turn(root,state,["tool/a.ts"],1000,{tools});turn(root,state,[],4000,{tools});await sleep();state.dirty=true;
 turn(root,state,[],5000,{tools});
 expect(openGroupsV1(groupEventsV1(root))[0]?.held).toBe("check-unavailable");
 broken=false;clock.ms=70_000;
 turn(root,state,[],70_000,{tools});await sleep();state.dirty=true;
 turn(root,state,[],71_000,{tools});
 expect([conflictedV1(root,"tool/a.ts"),openGroupsV1(groupEventsV1(root))]).toEqual([false,[]]);
});

test("publishing a change waits for the tool check and keeps it when it is red",async()=>{
 const root=temp(),clock={ms:1000},tools=gate(root,async()=>[red],clock);
 const run=(word:string)=>runChangeCommandV1({root,cwd:root,words:word.split(" "),language:"en",environment:{SEMIO_AGENT_ID:"one"},now:()=>1000,tools});
 write(root,"tool/a.ts","export {};\n");
 expect((await run("begin tool/a.ts")).code).toBe(0);
 const published=await run("publish");
 expect([published.code,conflictedV1(root,"tool/a.ts")]).toEqual([1,true]);
});

test("the guard's ports read the fleet journal of this machine, so a file another machine published is received",async()=>{
 const root=temp(),store=temp(),text="export {};\n",sha=groupHashV1(new TextEncoder().encode(text));
 write(root,".cache/f/machine.json",JSON.stringify({storeRoot:store}));
 write(store,"v1/origins/g1-m07/segments/000000000000.jsonl",`${JSON.stringify({version:1,hlc:`${String(Date.now()).padStart(13,"0")}-000000-g1-m07`,path:"theirs.ts",operation:"put",sha256:sha,bytes:11,executable:false,kind:"file",base:null})}\n`);
 const{journal}=guardPortsV1(root,"g1-m21");
 await journal!.refresh();
 expect(journal!.received("theirs.ts",sha)).toBe(true);
});

test("a new file that only an unchanged published file names is reached by the tools",()=>{
 const root=temp(),store=".🧬semio/🦑️repo/⚡️cache/implementation/repo",text='export const at=new URL("./later.ts",import.meta.url);\nimport "./more";\n';
 write(root,"tool/a.ts",text);
 write(root,`${store}/current.json`,JSON.stringify({digest:"d"}));
 write(root,`${store}/d.json`,JSON.stringify({files:[{path:"tool/a.ts",sha256:groupHashV1(new TextEncoder().encode(text)),imports:{}}]}));
 const ports=toolGatePortsV1(root);
 for(const path of["tool/later.ts","tool/more.ts","tool/unnamed.ts","other/later.ts"])write(root,path,"export {};\n");
 expect(["tool/a.ts","tool/later.ts","tool/more.ts","tool/unnamed.ts","other/later.ts"].map(path=>ports.reaches(path))).toEqual([true,true,true,false,false]);
});
