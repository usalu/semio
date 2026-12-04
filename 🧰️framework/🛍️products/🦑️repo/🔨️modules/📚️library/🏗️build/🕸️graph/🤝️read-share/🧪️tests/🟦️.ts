/** 🤝️ Contract: plans that ask the graph service for the same read share one read. A scenario table is replayed by the implementation and by an independent CPython model and both must give the declared result; a concurrency run of many plans over many owners reads every owner once; progress reaches every waiter; the last waiter to leave stops the read; the texts are English and German.
 * @see ../🟦️.ts
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {createReadShareV1,readKeyV1,readShareTextV1,READ_KEY_FIELDS_V1,READ_SHARE_POLICY_V1} from "../🟦️.ts";
import table from "./🔣️.json";

type Step={op:"join"|"cancel"|"settle"|"advance";w?:string;key?:string;keep?:boolean;read?:number;ok?:boolean;value?:number;ms?:number};
type Scenario={id:string;retain?:number;steps:Step[];expect:{reads:number;reused:number;abandoned:number;aborted:boolean[];outcomes:Record<string,string>}};
const flush=async():Promise<void>=>{for(let round=0;round<6;round++)await new Promise<void>(done=>setTimeout(done,0));};

async function replay(scenario:Scenario){
 let clock=0;const share=createReadShareV1<number>({retainMilliseconds:scenario.retain??0,now:()=>clock}),controllers=new Map<string,AbortController>(),outcomes:Record<string,string>={},reads:{ok:(value:number)=>void;fail:(error:Error)=>void;aborted:()=>boolean}[]=[];
 for(const step of scenario.steps){
  if(step.op==="join"){
   const controller=new AbortController();controllers.set(step.w!,controller);outcomes[step.w!]="pending";
   void share.run(step.key!,{signal:controller.signal},context=>new Promise<number>((ok,fail)=>{reads.push({ok,fail,aborted:()=>context.signal.aborted});}),step.keep===true).then(row=>{outcomes[step.w!]="ok:"+row.value;},error=>{outcomes[step.w!]=controllers.get(step.w!)!.signal.aborted?"cancelled":"failed";void error;});
  }else if(step.op==="cancel")controllers.get(step.w!)!.abort(new Error("cancelled"));
  else if(step.op==="settle"){const read=reads[step.read!-1]!;if(step.ok)read.ok(step.value!);else read.fail(new Error("refused"));}
  else clock+=step.ms!;
  await flush();
 }
 const stats=share.stats();
 return{reads:reads.length,reused:stats.reused,abandoned:stats.abandoned,aborted:reads.map(read=>read.aborted()),outcomes};
}

const oracle=JSON.parse(Bun.spawnSync(["python3","-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]).stdout.toString()) as Record<string,unknown>;

for(const scenario of table.scenarios as Scenario[])test("scenario: "+scenario.id,async()=>{
 const result=await replay(scenario);
 expect(result).toEqual(scenario.expect);
 expect(oracle[scenario.id]).toEqual(scenario.expect);
});

test("sixty-four plans over two hundred owners read every owner once, in one read, and all get the same value",async()=>{
 const share=createReadShareV1<Map<string,number>>(),ownerReads=new Map<string,number>(),owners=Array.from({length:200},(_,at)=>"owner"+at),key=readKeyV1({workspace:"w",arguments:["run-many"],agent:"a"});
 const read=async():Promise<Map<string,number>>=>{const found=new Map<string,number>();for(const owner of owners){ownerReads.set(owner,(ownerReads.get(owner)??0)+1);found.set(owner,owner.length);if(found.size%50===0)await new Promise<void>(done=>setTimeout(done,1));}return found;};
 const rows=await Promise.all(Array.from({length:64},(_,at)=>share.run(key,{},read).then(row=>({at,...row}))));
 expect(ownerReads.size).toBe(200);
 expect([...ownerReads.values()].every(count=>count===1)).toBe(true);
 expect(new Set(rows.map(row=>row.value)).size).toBe(1);
 expect(rows.filter(row=>row.shared).length).toBe(63);
 const stats=share.stats();expect(stats).toEqual({reads:1,joined:63,reused:0,abandoned:0,inFlight:0,retained:0});
});

test("plans split by target of one batch read once, then reuse inside the retention while the service queues them; another batch or no batch reads again",async()=>{
 let clock=0,calls=0;const share=createReadShareV1<number>({now:()=>clock}),read=async():Promise<number>=>++calls;
 const keyOf=(batch:string|null)=>readKeyV1({batch,workspace:"w",arguments:["x"]});
 await share.run(keyOf("b1"),{},read,true);clock+=READ_SHARE_POLICY_V1.retainMilliseconds-1;
 await share.run(keyOf("b1"),{},read,true);
 expect(calls).toBe(1);
 await share.run(keyOf("b2"),{},read,true);await share.run(keyOf(null),{},read);await share.run(keyOf(null),{},read);
 expect(calls).toBe(4);
 clock+=READ_SHARE_POLICY_V1.retainMilliseconds;await share.run(keyOf("b1"),{},read,true);
 expect(calls).toBe(5);
});

test("progress reaches every waiter, a waiter that joins late first gets the last frame, and the report is wanted when any waiter wants it",async()=>{
 const share=createReadShareV1<string>(),seen:Record<string,unknown[][]>={a:[],b:[]};let wanted:boolean[]=[];
 let step!:(value:string)=>void;
 const first=share.run("k",{onProgress:(...frame)=>{seen.a!.push([...frame]);}},async context=>{await context.progress(1,{phase:"load"},true);wanted.push(context.wantsReport());await new Promise<void>(done=>{step=()=>done();});wanted.push(context.wantsReport());await context.progress(2,{phase:"done"},true);return "v";});
 await flush();
 const second=share.run("k",{onProgress:(...frame)=>{seen.b!.push([...frame]);},wantsReport:()=>true},async()=>"never");
 await flush();step("go");await Promise.all([first,second]);
 expect(seen.a).toEqual([[1,{phase:"load"},true],[2,{phase:"done"},true]]);
 expect(seen.b).toEqual([[1,{phase:"load"},true],[2,{phase:"done"},true]]);
 expect(wanted).toEqual([false,true]);
});

test("a waiter whose progress callback throws neither stops the read nor the other waiters",async()=>{
 const share=createReadShareV1<number>();let finish!:()=>void;const got:number[]=[];
 const first=share.run("k",{onProgress:()=>{throw new Error("socket closed");}},async context=>{await context.progress("x");await new Promise<void>(done=>{finish=done;});return 4;});
 await flush();
 const second=share.run("k",{onProgress:()=>{got.push(1);}},async()=>0);
 await flush();finish();
 expect((await Promise.all([first,second])).map(row=>row.value)).toEqual([4,4]);
});

test("the last waiter to leave stops the read with a bilingual reason; a waiter that was already cancelled never starts one",async()=>{
 const share=createReadShareV1<number>(),one=new AbortController();let reason:unknown;
 const waiting=share.run("k",{signal:one.signal},context=>new Promise<number>((_ok,fail)=>{context.signal.addEventListener("abort",()=>{reason=context.signal.reason;fail(context.signal.reason);});}));
 await flush();one.abort(new Error("gone"));
 await expect(waiting).rejects.toThrow("gone");
 expect((reason as {code:string}).code).toBe("abandoned");
 expect((reason as Error).message).toBe("The shared read ended because its last waiter left. / Das gemeinsame Lesen endete, weil sein letzter Wartender ging.");
 const early=new AbortController();early.abort(new Error("early"));let started=0;
 await expect(share.run("j",{signal:early.signal},async()=>{started++;return 1;})).rejects.toThrow("early");
 await flush();expect(started).toBe(1);
 expect(share.stats().inFlight).toBe(0);
});

test("the key is the declared fields in the declared order, a missing field is null, and any field that differs separates the reads",()=>{
 expect(READ_KEY_FIELDS_V1).toEqual(["batch","workspace","root","arguments","tool","graphPolicy","grant","owner","snapshot","agent","parent","dirty","cursor"]);
 const base={workspace:"w",root:"/r",arguments:["run"],tool:"nx",graphPolicy:"current",agent:"a"};
 expect(readKeyV1(base)).toBe(JSON.stringify([null,"w","/r",["run"],"nx","current",null,null,null,"a",null,null,null]));
 const keys=new Set([readKeyV1(base)]);
 for(const [field,value] of [["batch","b"],["workspace","x"],["root","/s"],["arguments",["other"]],["tool","bazel"],["graphPolicy","fresh"],["grant","g"],["owner","o"],["snapshot","sha256:"+"a".repeat(64)],["agent","b"],["parent","p"],["dirty",{paths:["x"]}],["cursor","c"]] as const)keys.add(readKeyV1({...base,[field]:value}));
 expect(keys.size).toBe(14);
});

test("the texts are English and German in one line",()=>{
 expect(readShareTextV1("failed",{cause:"boom"})).toBe("The shared read failed: boom / Das gemeinsame Lesen schlug fehl: boom");
});
