/** 🧷️ An author's own text is never lost when a set ends, and a file the hub refused to send holds its whole set.
 * @see ../✍️change/🟦️.ts
 * @see ../🟦️.ts `keptTextsV1` */
import {afterAll,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictedV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {forgetGroupContentV1,groupContentV1,groupEventsV1,groupHashV1,keptTextsV1,openGroupsV1,saveGroupContentV1} from "../🟦️.ts";
import {runChangeCommandV1,runChangeV1} from "../✍️change/🟦️.ts";
import type {CompileStateV1} from "../🚦️gate/🚪️release/🟦️.ts";
import {GUARD_SWITCH_PATH_V1} from "../🛡️guard/🎚️switch/🟦️.ts";
import vectors from "./🧫️fixtures/🧷️keeps.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-keeps-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const encode=(text:string):Uint8Array=>new TextEncoder().encode(text),hash=(text:string):string=>groupHashV1(encode(text));
const run=(root:string,words:string,reason?:string)=>runChangeV1({root,cwd:root,words:words.split(" "),language:"en",environment:{SEMIO_AGENT_ID:"one"},now:()=>1000,...reason?{reason}:{}});
const group=(root:string):string=>openGroupsV1(groupEventsV1(root))[0]!.group;

const AUTHOR='import {x} from "./m.ts";\nexport const y=x; // von mir, mit Umlaut ä und 🧷️\n',OWN="export const x=1;\n",THEIRS='export const y="theirs";\n';
const passed:CompileStateV1={state:"passed",reason:"passed",problems:[]},failed:CompileStateV1={state:"red",reason:"red",problems:[{path:"a/m.ts",reason:"compile:no"}]};

function begun():string{
 const root=temp();
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"asked",machines:["*"]}));write(root,"a/i.ts","export const y=1;\n");
 run(root,"begin a/i.ts a/m.ts");
 write(root,"a/i.ts",AUTHOR);write(root,"a/m.ts",OWN);
 return root;
}

const publish=(root:string,state:CompileStateV1,theirs:readonly string[]=[],refused:(path:string)=>string|undefined=()=>undefined)=>{
 const compile={peek:()=>state,known:()=>state,settle:async()=>state,changed:()=>{},stop:()=>{}},received=(_:string,sha256:string):boolean=>theirs.some(text=>hash(text)===sha256);
 return runChangeCommandV1({root,cwd:root,words:["publish"],language:"en",environment:{SEMIO_AGENT_ID:"one"},now:()=>2000,journal:{refresh:async()=>{},received,refused,compile}});
};
const held=(root:string):boolean=>conflictedV1(root,"a/i.ts")&&conflictedV1(root,"a/m.ts");

describe("own texts",()=>{
 test.each(vectors)("$id",row=>{
  const root=temp();write(root,"a.ts","start\n");run(root,"begin a.ts");
  const id=group(root);
  for(const name of row.own)saveGroupContentV1(root,id,"a.ts",encode(name+"\n"));
  for(const name of row.received)forgetGroupContentV1(root,id,"a.ts",hash(name+"\n"));
  write(root,"a.ts",row.tree+"\n");
  expect(run(root,"release","done").code).toBe(0);
  const kept=join(root,".cache","f","groups","kept",id);
  for(const[name,age]of Object.entries(row.copied as Record<string,string>))expect(readFileSync(join(kept,age==="newest"?"a.ts":`a.ts.${hash(name+"\n").slice(0,12)}`),"utf8")).toBe(name+"\n");
  expect(keptTextsV1(root,id).map(found=>[readFileSync(join(root,found.place),"utf8").trim(),found.copied])).toEqual(row.named.map(name=>[name,true]));
  expect(existsSync(join(root,".cache","f","groups",id))).toBe(false);
 });
 test("the Python oracle agrees with every vector",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️keeps.py"),join(import.meta.dir,"🧫️fixtures","🧷️keeps.json")],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.length,failures:[]}]);
 });
 test("a publish does not record a version from another machine as this machine's own",async()=>{
  const root=begun();
  await publish(root,failed);
  write(root,"a/i.ts",THEIRS);
  await publish(root,failed,[THEIRS]);
  expect(groupContentV1(root,group(root)).get("a/i.ts")).toBe(hash(AUTHOR));
 });
 test("a group whose own text cannot be copied keeps its folder and says where, in English and German",()=>{
  for(const language of["en","de"] as const){
   const root=temp();write(root,"a.ts","start\n");run(root,"begin a.ts");
   const id=group(root),folder=join(root,".cache","f","groups",id);
   saveGroupContentV1(root,id,"a.ts",encode("mine\n"));rmSync(join(folder,"content",hash("mine\n")));write(root,"a.ts","other\n");
   const done=runChangeV1({root,cwd:root,words:["release"],reason:"r",language,environment:{SEMIO_AGENT_ID:"one"},now:()=>1000});
   expect([done.code,existsSync(folder),done.lines[1]!.startsWith("a.ts: "),done.lines[1]!.includes(`.cache/f/groups/${id}/content/`)]).toEqual([0,true,true,true]);
   expect(done.lines[1]!.includes(language==="en"?"could not be copied":"ließ sich nicht kopieren")).toBe(true);
  }
 });
});

describe("a refused member",()=>{
 test("holds the whole set and is named with the reason",async()=>{
  const root=begun(),done=await publish(root,passed,[],path=>path==="a/m.ts"?"refused":undefined);
  expect([done.code,done.lines[0]!.startsWith("a/m.ts: "),done.lines[0]!.includes("(refused)"),held(root),openGroupsV1(groupEventsV1(root)).length]).toEqual([1,true,true,true,1]);
  const again=await publish(root,passed);
  expect([again.code,openGroupsV1(groupEventsV1(root)).length]).toEqual([0,0]);
 });
 test("holds the set also when the refusal arrives between the question and the release",async()=>{
  let asked=0;
  const root=begun(),done=await publish(root,passed,[],path=>++asked>2&&path==="a/m.ts"?"rival":undefined);
  expect([done.code,done.lines[0]!.includes("(rival)"),held(root)]).toEqual([1,true,true]);
 });
 test("while another member is replaced: the release by hand keeps the author's text word for word and names it",async()=>{
  const root=begun(),refused=(path:string):string|undefined=>path==="a/m.ts"?"refused":undefined;
  expect((await publish(root,passed,[],refused)).code).toBe(1);
  const id=group(root);
  write(root,"a/i.ts",THEIRS);
  expect((await publish(root,passed,[THEIRS],refused)).code).toBe(1);
  const done=run(root,"release","the sync refuses one file"),place=`.cache/f/groups/kept/${id}/a/i.ts`;
  expect([done.code,done.lines.some(line=>line.startsWith("a/i.ts: ")&&line.includes(place))]).toEqual([0,true]);
  expect(Buffer.compare(readFileSync(join(root,place)),Buffer.from(AUTHOR,"utf8"))).toBe(0);
  expect(readFileSync(join(root,"a/i.ts"),"utf8")).toBe(THEIRS);
 });
});

