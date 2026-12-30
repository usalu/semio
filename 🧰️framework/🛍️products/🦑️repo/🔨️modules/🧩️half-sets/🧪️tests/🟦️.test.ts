/** 🧩️ Half-sent changes: the shared vectors (played again by Python), and looks over injected clocks, contents and answers of the sender.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve,sep} from "node:path";
import {halfHasV1,runHalfSetsV1} from "../🔌️adapters/🟦️.ts";
import type {ArrivalEventV1} from "../../🤝️shared-worktree/🧩️change-group/🛬️arrival/📒️journal/🟦️.ts";
import {HALF_POLICY_V1,halfMessageV1,halfMissingV1,halfPassV1,halfTakeV1,halfWhereV1,type HalfOpenV1,type HalfPortsV1,type HalfRowV1,type HalfStateV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import shipped from "../🎚️switch/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const CLOCK=1_800_000_000_000,MINUTE=60_000,validate=(name:string)=>new Ajv({strict:false}).compile({$ref:`#/definitions/${name}`,definitions:schema.definitions});

test("vectors, switch and texts fit their schema and Python judges the vectors the same",()=>{
 expect([validate("Vectors")(fixture),validate("Switch")(shipped),Object.values(texts).every(row=>row.en!==""&&row.de!=="")]).toEqual([true,true,true]);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,()=>{
 const view={text:(path:string)=>(row.live as readonly string[]).includes(path)?"":undefined};
 expect(halfMissingV1(row.path,row.after,row.before??undefined,view,fixture.ignore)).toEqual([...row.missing].sort());
});

function world(){
 const live=new Set<string>(),contents=new Map<string,string>(),rows:HalfRowV1[]=[],told:{to:string;key:string;en:string}[]=[],asked:string[]=[],state:HalfStateV1=new Map(),held=new Set<string>();
 let number=0;
 const event=(origin:string,path:string,text:string|null,atMs:number,before:string|null=null):ArrivalEventV1=>{
  if(text!==null)contents.set(`sha ${text}`,text);
  if(before!==null)contents.set(`sha ${before}`,before);
  return{hlc:`${atMs}-${String(number++).padStart(6,"0")}-${origin}`,origin,operation:text===null?"delete":"put",sha256:text===null?null:`sha ${text}`,base:null,path,baseKnown:true,head:before===null?undefined:{hlc:`${atMs-1}-000000-x`,origin:"g1-m11",operation:"put",sha256:`sha ${before}`,base:null}};
 };
 const set={tells:true,answer:"sent" as "sent"|"already"|"unreachable",silent:false};
 const ports=(now:number):HalfPortsV1=>({hub:"g1-server",now:()=>now,tells:()=>set.tells,ignoreText:()=>"",view:{text:path=>live.has(path)?"":undefined},content:sha=>contents.get(sha),log:row=>rows.push(row),
  has:async(machine,paths)=>{asked.push(machine);return set.silent?new Map():new Map(paths.map(path=>[path,held.has(path)]));},notify:async(to,key,en)=>{told.push({to,key,en});return set.answer;}});
 return{port:ports,live,rows,told,asked,state,held,event,set,contents,take:(now:number,...events:ArrivalEventV1[])=>halfTakeV1(state,events,ports(now)),look:(now:number)=>halfPassV1(ports(now),state),states:()=>rows.map(row=>[row.path,row.state,row.where,row.seconds])};
}
const A='import "./new.ts";\n',B="export {};\n";

test("a set that becomes whole within its minute is never named",async()=>{
 const w=world();
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await w.look(CLOCK+30_000);w.live.add("s/new.ts");await w.look(CLOCK+61_000);
 expect([w.rows,w.asked,w.state.size]).toEqual([[],[],0]);
});

test("a held new file is named after a minute, told once after five and closed with its duration",async()=>{
 const w=world();w.held.add("s/new.ts");
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await w.look(CLOCK+61_000);await w.look(CLOCK+2*MINUTE);
 expect([w.states(),w.told.length]).toEqual([[["s/a.ts","half","held",61]],0]);
 await w.look(CLOCK+5*MINUTE);await w.look(CLOCK+20*MINUTE);
 expect([w.told.length,w.told[0]!.to,w.told[0]!.en.includes("s/a.ts names s/new.ts"),w.asked.length]).toEqual([1,"g1-m21",true,2]);
 w.live.add("s/new.ts");await w.look(CLOCK+30*MINUTE);
 expect([w.states().slice(1),w.state.size,w.rows.every(row=>validate("Row")(row))]).toEqual([[["s/a.ts","told","held",300],["s/a.ts","whole","held",1800]],0,true]);
});

test("many halves of one machine are one message, a silent machine is asked again later",async()=>{
 const w=world();w.set.answer="unreachable";
 w.take(CLOCK,...Array.from({length:12},(_,at)=>w.event("g1-m03",`s/a${at}.ts`,`import "./n${at}.ts";\n`,CLOCK,B)));
 await w.look(CLOCK+5*MINUTE);
 expect([w.told.length,w.told[0]!.en.includes("And 4 more."),w.rows.filter(row=>row.state==="told").length]).toEqual([1,true,0]);
 await w.look(CLOCK+6*MINUTE);expect(w.told.length).toBe(1);
 w.set.answer="sent";await w.look(CLOCK+16*MINUTE);
 expect([w.told.length,w.rows.filter(row=>row.state==="told").length,w.rows[0]!.where]).toEqual([2,12,"absent"]);
});

test("a newer text is judged against the text before the first, and a landing or a deletion ends the watch",async()=>{
 const w=world();
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B),w.event("g1-m21","s/b.ts",A,CLOCK,B),w.event("g1-m21","s/c.ts",A,CLOCK,B));
 await w.look(CLOCK+61_000);
 w.take(CLOCK+2*MINUTE,w.event("g1-m21","s/a.ts",`${A}export const x=1;\n`,CLOCK+2*MINUTE,A),w.event("g1-server","s/b.ts",B,CLOCK+2*MINUTE,A),w.event("g1-m21","s/c.ts",null,CLOCK+2*MINUTE,A));
 await w.look(CLOCK+4*MINUTE);
 expect([w.states().slice(3),[...w.state.keys()]]).toEqual([[["s/c.ts","removed","absent",120],["s/b.ts","whole","absent",240]],["s/a.ts"]]);
});

test("in observe mode nobody is told, and the hub's own sendings are not watched",async()=>{
 const w=world();w.set.tells=false;
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B),w.event("g1-server","s/b.ts",A,CLOCK,B));
 await w.look(CLOCK+6*MINUTE);
 await w.look(CLOCK+7*MINUTE);
 expect([w.states(),w.told,w.asked.length]).toEqual([[["s/a.ts","half","absent",360]],[],1]);
});

test("a watch replaced while the sender is asked is neither logged nor told",async()=>{
 const w=world();
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B));
 const looking=w.look(CLOCK+6*MINUTE);
 w.take(CLOCK+6*MINUTE,w.event("g1-m21","s/a.ts",B,CLOCK+6*MINUTE,A));
 await looking;
 expect([w.rows,w.told]).toEqual([[],[]]);
});

test("the answers of the sender: held, absent, not known",()=>{
 const missing=["a","b"];
 expect([halfWhereV1(missing,new Map([["a",false],["b",true]])),halfWhereV1(missing,new Map([["a",false],["b",false]])),halfWhereV1(missing,new Map([["a",false]]))]).toEqual(["held","absent","unknown"]);
 const open:HalfOpenV1={hlc:`${CLOCK}-0-x`,sender:"x",path:"s/a.ts",after:"",before:null,sinceMs:CLOCK,missing:["s/{path}.ts"],where:"held",judged:true,told:false,askedMs:0};
 expect(halfMessageV1("held",[open]).de).toContain("s/a.ts nennt s/{path}.ts.");
});

test("a listing of the sender says what is there; a damaged, late or failed answer says nothing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"half-"));scratch.push(root);
 const ask=(source:string)=>{const file=join(root,`${Bun.hash(source)}.mjs`);writeFileSync(file,source);return halfHasV1(root,"g1-m21",["s/a.ts","s/b.ts","t/c.ts","u/d.ts"],undefined,[process.execPath,file]);};
 const answer={result:{rows:[{dir:"s",entries:[[encodeURIComponent("a.ts"),"f",1,1]]},{dir:"t",error:"missing"},{dir:"u",entries:[]}],truncated:["u"]}};
 expect([...await ask(`await Bun.stdin.text();console.log(${JSON.stringify(JSON.stringify(answer))})`)]).toEqual([["s/a.ts",true],["s/b.ts",false],["t/c.ts",false]]);
 expect([(await ask("console.log('{')")).size,(await ask("process.exit(3)")).size,HALF_POLICY_V1.askMilliseconds<60_000]).toEqual([0,0,true]);
});

test("a machine that never answers holds nobody up, is asked once, and is judged when it answers",async()=>{
 const w=world(),asked:string[]=[];let answer:((value:ReadonlyMap<string,boolean>)=>void)|undefined;w.held.add("s/new.ts");
 const ports=(now:number):HalfPortsV1=>({...w.port(now),has:(machine,paths,signal)=>{asked.push(machine);return machine==="g1-m03"?new Promise(done=>{answer=done;}):w.port(now).has(machine,paths,signal);}});
 w.take(CLOCK,w.event("g1-m03","s/slow.ts",A,CLOCK,B),w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await halfPassV1(ports(CLOCK+61_000),w.state,undefined,20);
 expect([w.states(),asked.sort()]).toEqual([[["s/a.ts","half","held",61]],["g1-m03","g1-m21"]]);
 await halfPassV1(ports(CLOCK+2*MINUTE),w.state,undefined,20);
 expect([w.rows.length,asked]).toEqual([1,["g1-m03","g1-m21"]]);
 answer!(new Map([["s/new.ts",true]]));await Bun.sleep(1);
 await halfPassV1(ports(CLOCK+3*MINUTE),w.state,undefined,20);
 expect([w.states().slice(1),asked]).toEqual([[["s/slow.ts","half","held",180]],["g1-m03","g1-m21"]]);
});

test("an answer that fails counts as no answer and the machine is asked again later",async()=>{
 const w=world();let asked=0;
 const ports=(now:number):HalfPortsV1=>({...w.port(now),has:async()=>{asked++;throw new Error("closed");}});
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await halfPassV1(ports(CLOCK+61_000),w.state,undefined,20);
 expect([w.states(),asked]).toEqual([[["s/a.ts","half","unknown",61]],1]);
 await halfPassV1(ports(CLOCK+6*MINUTE),w.state,undefined,20);
 expect(asked).toBe(2);
});

const checkout=(originId:string):string=>{
 const root=mkdtempSync(join(tmpdir(),"half-sets-"));scratch.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});mkdirSync(join(root,"store","v1","origins","g1-m21","segments"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId,storeRoot:join(root,"store")}));
 return root;
};

test("a machine that is not the hub ends at once and writes nothing",async()=>{
 const root=checkout("g1-m21");
 expect([await runHalfSetsV1(root,new AbortController().signal,()=>{}),existsSync(join(root,"🗑️generated"))]).toEqual(["not-the-hub",false]);
});

test("on the hub the loop reads the journals, gives a sign of life, and a second one steps back",async()=>{
 const root=checkout("g1-server"),stop=new AbortController(),w=world(),now=Date.now(),beatFile=join(root,"🗑️generated","half-sets","g1-server.beat.json");
 w.contents.set("sha a",A);
 const put={version:1,hlc:`${now-120_000}-000000-g1-m21`,operation:"put",path:"s/a.ts",sha256:"sha a",base:null};
 writeFileSync(join(root,"store","v1","origins","g1-m21","segments","0.jsonl"),`${JSON.stringify(put)}\n`);
 const running=runHalfSetsV1(root,stop.signal,()=>{},{...w.port(now),now:Date.now});
 while(!existsSync(beatFile))await Bun.sleep(5);
 const beat=JSON.parse(readFileSync(beatFile,"utf8")) as {passes:number;halves:number;error:string|null;pid:number};
 writeFileSync(beatFile,JSON.stringify({...beat,pid:beat.pid+1,atMs:Date.now()}));
 expect([beat.passes,beat.halves,beat.error,w.rows.map(row=>row.state),await runHalfSetsV1(root,new AbortController().signal,()=>{})]).toEqual([1,1,null,["half"],"already-running"]);
 stop.abort();
 expect(await running).toBe("stopped");
},20_000);

test("no source of the repository outside this module names it, so no service has it in its list",()=>{
 const own=resolve(import.meta.dir,".."),modules=resolve(own,".."),name=own.slice(own.lastIndexOf(sep)+1),found:string[]=[];
 const walk=(folder:string):void=>{for(const entry of readdirSync(folder,{withFileTypes:true})){const path=join(folder,entry.name);if(path===own||["node_modules","🗑️generated","📤️dist","target","dist"].includes(entry.name))continue;if(entry.isDirectory())walk(path);else if(/\.(?:ts|tsx|mjs|js)$/u.test(entry.name)&&readFileSync(path,"utf8").includes(`${name}/`))found.push(path);}};
 walk(modules);
 expect(found).toEqual([]);
},30_000);
