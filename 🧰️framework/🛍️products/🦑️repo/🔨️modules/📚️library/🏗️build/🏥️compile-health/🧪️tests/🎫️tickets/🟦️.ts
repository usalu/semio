import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {healthDetailsOfCargoV1,healthSlugV1,healthTicketDigestV1,healthTicketFactsV1,healthTicketFindV1,healthTicketKeyV1,healthTicketPlanV1,healthTicketReportV1,healthTicketSyncV1,type HealthTicketFactV1,type HealthTicketFoundV1,type HealthTicketPolicyV1} from "../../🎫️tickets/🟦️.ts";
import {healthFaultV1,healthRoundV1,type HealthTicketInputV1} from "../../🏃️round/🟦️.ts";
import {readRustPolicyV1,rustGraphOfIndexV1} from "../../../🦀️rust-change/🟦️.ts";
import {runHealthCliV1} from "../../⌨️command/🟦️.ts";
import {runHealth} from "../../../🌐️remote-execution/🛰️sidecar/🏥️health/🟦️.ts";
import type {HealthPolicyV1,HealthRecordV1} from "../../🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-health-tickets-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {slugs:string[];keys:unknown[];details:Record<string,unknown[]>;renderedFirst:string;plans:Record<string,string[][]>};
const rules:HealthTicketPolicyV1={...(policy as HealthPolicyV1).tickets,families:fixture.families,errorsPerCrate:fixture.cargo.errorsPerCrate};
const fact=(crate:string,status:"broken"|"ok"|"blocked"):HealthTicketFactV1=>({key:{crate,family:"tests",workspace:"Cargo.toml",title:crate,slug:crate.toUpperCase()},status,details:status==="broken"?[{error:{code:"E0425",message:"cannot find value",file:`crates/${crate}/src/lib.rs`,line:3},rendered:"error[E0425]: cannot find value"}]:[]});
const revision={id:"stage-20261205T120000-abcdef",atMs:1796472000000,landings:9};

test("the slug, the ticket of a crate check, the first errors of a cargo stream and the ticket plan equal the fixture and the Python oracle",()=>{
 expect(fixture.slugs.map(row=>healthSlugV1(row.title))).toEqual(fixture.slugs.map(row=>row.slug));
 expect(oracle.slugs).toEqual(fixture.slugs.map(row=>row.slug));
 const keys=fixture.keys.map(row=>healthTicketKeyV1(row.crate,row.family,"Cargo.toml",rules)).map(({crate,family,title,slug})=>({crate,family,title,slug}));
 expect(keys).toEqual(fixture.keys);expect(oracle.keys).toEqual(fixture.keys);
 const details=healthDetailsOfCargoV1(fixture.cargo.lines.join("\n"),fixture.cargo.strip,rules);
 expect(Object.fromEntries([...details].map(([crate,rows])=>[crate,rows.map(row=>row.error)]))).toEqual(fixture.cargo.expect as never);
 expect(oracle.details).toEqual(fixture.cargo.expect as never);
 expect(details.get("semio-plugin-tests-16")![0]!.rendered).toBe(fixture.cargo.renderedFirst);expect(oracle.renderedFirst).toBe(fixture.cargo.renderedFirst);
 for(const row of fixture.plans){
  const found=(slug:string):HealthTicketFoundV1|undefined=>slug in row.tickets?{id:"26/12/05/"+slug,folder:"/t/"+slug,open:(row.tickets as Record<string,boolean>)[slug]!}:undefined;
  const got=healthTicketPlanV1(row.facts.map(([crate,status])=>fact(crate!,status as "broken")),found).map(action=>[action.kind,action.fact.key.slug]);
  expect([row.id,got]).toEqual([row.id,row.expect]);expect([row.id,oracle.plans[row.id]]).toEqual([row.id,row.expect]);
 }
});

test("the facts of a finished job: broken crates carry their first errors (or the first error alone) and blame, built crates are ok, skipped ones blocked; an unfinished job has none",()=>{
 const job={id:"tests:Cargo.toml:x",family:"tests",workspace:"Cargo.toml",crates:["a","b","c"]},blame={fromMs:0,toMs:1,windowExact:false,candidates:[]};
 const facts=healthTicketFactsV1({job,state:"done",errors:new Map([["b",{message:"boom"}]]),built:new Set(["a"]),details:new Map(),blame:crate=>crate==="b"?blame:undefined},rules);
 expect(facts.map(row=>[row.key.crate,row.status,row.details.map(detail=>detail.rendered)])).toEqual([["a","ok",[]],["b","broken",["boom"]],["c","blocked",[]]]);
 expect(facts[1]!.blame).toEqual(blame);expect(facts[1]!.key.slug).toBe("REPAIR-B-TEST-BUILD");
 expect(healthTicketFactsV1({job,state:"yielded",errors:new Map(),built:new Set(),details:new Map(),blame:()=>undefined},rules)).toEqual([]);
});

test("a sync opens a ticket through repo ticket with the policy's emoji, goal and client, writes the report and marker once, leaves unchanged errors alone, reopens a closed ticket, closes a repaired one and reports a failed command",scratch(async root=>{
 const calls:string[][]=[],tickets=join(root,...rules.root,"🎆️26","🌙️12","☀️05");
 const make=(slug:string,status:string)=>{mkdirSync(join(tickets,slug),{recursive:true});writeFileSync(join(tickets,slug,"🎫️ticket.json"),JSON.stringify({title:slug,status}));};
 const run=async(argv:readonly string[])=>{calls.push([...argv]);if(argv[1]==="open")make(String(argv.find(item=>item.startsWith("--title="))).slice(8).toUpperCase().replaceAll(" ","-"),"open");if(argv[1]==="reopen")make(argv[2]!.split("/")[3]!,"open");if(argv[1]==="close"&&argv[2]!.endsWith("FAIL"))return {code:1,stdout:"",stderr:"ticket is locked"};return {code:0,stdout:"{}",stderr:""};};
 const broken={...fact("a","broken"),key:{...fact("a","broken").key,title:"A",slug:"A"}},sync=(actions:ReturnType<typeof healthTicketPlanV1>)=>healthTicketSyncV1({root,actions,revision,origin:"g1-m07",command:"cargo -- check --tests -p a"},{run,now:()=>revision.atMs},rules);
 const find=(slug:string)=>healthTicketFindV1(root,slug,rules);
 const opened=await sync(healthTicketPlanV1([broken],find));
 expect(opened).toEqual([{kind:"open",slug:"A",id:"26/12/05/A"}]);
 expect(calls[0]!.slice(0,3)).toEqual(["ticket","open","--emoji=🩹"]);
 expect(calls[0]).toContain("--goal=🎯runningframework");expect(calls[0]).toContain("--client="+rules.client);expect(calls[0]).toContain("--no-issue");
 expect(calls[0]!.find(item=>item.startsWith("--prompt="))).toContain("first-errors.md");
 const report=readFileSync(join(tickets,"A",rules.report),"utf8"),marker=JSON.parse(readFileSync(join(tickets,"A",rules.marker),"utf8"));
 expect(report).toContain("# 🩹 First Errors of `a` (tests)");expect(report).toContain("error[E0425]: cannot find value");expect(report).toContain("Reproduce: `repo cargo -- check --tests -p a`");
 expect(marker).toMatchObject({version:1,crate:"a",family:"tests",status:"broken",revision:revision.id,origin:"g1-m07",digest:healthTicketDigestV1(broken.details)});
 expect(await sync(healthTicketPlanV1([broken],find))).toEqual([{kind:"unchanged",slug:"A",id:"26/12/05/A"}]);
 const changed={...broken,details:[{error:{message:"other"},rendered:"other"}]};
 expect((await sync(healthTicketPlanV1([changed],find)))[0]!.kind).toBe("update");
 expect(readFileSync(join(tickets,"A",rules.report),"utf8")).toContain("other");
 const closed=await sync(healthTicketPlanV1([{...broken,status:"ok",details:[]}],find));
 expect(closed).toEqual([{kind:"close",slug:"A",id:"26/12/05/A"}]);
 expect(calls.at(-1)!.slice(0,3)).toEqual(["ticket","close","26/12/05/A"]);
 expect(calls.at(-1)).toContain("--files=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/A/"+rules.marker);
 make("A","closed");
 expect((await sync(healthTicketPlanV1([broken],find)))[0]).toEqual({kind:"reopen",slug:"A",id:"26/12/05/A"});
 expect(calls.at(-1)!.slice(0,3)).toEqual(["ticket","reopen","26/12/05/A"]);
 make("FAIL","open");
 const failing={...fact("fail","ok"),key:{...fact("fail","ok").key,slug:"FAIL"}};
 expect((await sync(healthTicketPlanV1([failing],find)))[0]).toEqual({kind:"close",slug:"FAIL",id:"26/12/05/FAIL",failed:"ticket is locked"});
 expect(healthTicketFindV1(root,"NONE",rules)).toBeUndefined();
 expect(healthTicketReportV1({fact:{...broken,blame:{fromMs:0,toMs:1,windowExact:true,candidates:[{id:"roll-1",lane:"H2",title:"edit a",atMs:revision.atMs,exact:true}]}},revision,origin:"g1-m07",command:"x",atMs:revision.atMs},{...rules,language:"de"})).toContain("## Landungen, die es wahrscheinlich brachen");
}));

const graph=rustGraphOfIndexV1({byDirectory:new Map([["crates/a","a"],["crates/b","b"],["wasm/w","w"]]),dependencies:new Map([["a",[]],["b",[]],["w",[]]]),workspaces:new Map([["a","Cargo.toml"],["b","Cargo.toml"],["w","✏️s/🔌️plugins/Cargo.toml"]])});
const stream=(members:readonly string[],broken:readonly string[])=>members.map(name=>JSON.stringify(broken.includes(name)?{reason:"compiler-message",package_id:`path+file:///snap/crates/${name}#0.1.0`,message:{level:"error",message:"cannot find value",code:{code:"E0425"},rendered:"error[E0425]: cannot find value\n --> /snap/crates/"+name+"/src/lib.rs:3:1",spans:[{is_primary:true,file_name:`/snap/crates/${name}/src/lib.rs`,line_start:3}]}}:{reason:"compiler-artifact",package_id:`path+file:///snap/crates/${name}#0.1.0`})).join("\n");

test("a round on demand runs every open job of the chosen family here at once although the machine is busy, the last round just began and peers are idle, and hands every finished job's facts to the ticket port",async()=>{
 const store:HealthRecordV1[]=[{version:1,origin:"g1-m02",atMs:1000,revision:{id:"old",atMs:10,landings:1},startedAtMs:999_000,planned:1,jobs:[],covered:{},counts:{ok:0,broken:0,blocked:0},rows:[]}];
 const heard:HealthTicketInputV1[]=[],ran:string[]=[],notices:string[]=[];
 const result=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s",demand:true,family:"tests"},{
  now:()=>1_000_000,landings:()=>[{id:"L1",lane:"H1",title:"t",atMs:500,paths:["crates/b/src/lib.rs"],exact:false}],records:()=>[...store],publish:()=>{},graph:()=>graph,source:()=>()=>"",
  self:{origin:"g1-m01",load:0,cores:8,freeMegabytes:16384},peers:()=>[{origin:"g1-m09",ready:true,idle:true}],languages:["en"],environment:{},busy:async()=>true,sleep:async()=>{},
  snapshot:async()=>({root:"/snap",digest:"sha256:1"}),
  notice:line=>notices.push(line),
  run:async request=>{ran.push(request.argv.join(" "));store.push({version:1,origin:"g1-m09",atMs:1_000_000,revision:{id:"L1",atMs:500,landings:1},startedAtMs:999_000,planned:2,jobs:[{id:"tests:✏️s/🔌️plugins/Cargo.toml:"+createHash("sha256").update("w").digest("hex").slice(0,8),family:"tests",state:"done",crates:1,seconds:1,code:0,atMs:1_000_000}],covered:{},counts:{ok:1,broken:0,blocked:0},rows:[]});const members=[...request.argv.join(" ").matchAll(/-p (\S+)/gu)].map(hit=>hit[1]!);return {code:101,stdout:stream(members,["b"]),stderr:""};},
  tickets:async input=>{heard.push(input);return [];},
 },policy as never);
 expect(result.state).toBe("ran");
 expect(ran.length,"the tests job of the root workspace; the plugin workspace's job was finished meanwhile by g1-m09; no wasm job").toBe(1);expect(ran[0]).toContain("check --keep-going --tests");expect(ran[0]).not.toContain("wasm32");
 expect(notices.some(line=>line.includes("was finished by another machine for this revision meanwhile"))).toBe(true);expect(result.left).toBe(0);
 expect(heard).toHaveLength(1);expect(heard[0]!.root).toBe("/live");expect(heard[0]!.origin).toBe("g1-m01");expect(heard[0]!.command).toBe(ran[0]);
 expect(heard[0]!.facts.map(row=>[row.key.crate,row.status])).toEqual([["a","ok"],["b","broken"]]);
 expect(heard[0]!.facts[1]!.details[0]!.rendered).toBe("error[E0425]: cannot find value\n --> crates/b/src/lib.rs:3:1");
 expect(heard[0]!.facts[1]!.details[0]!.error.file).toBe("crates/b/src/lib.rs");
});

test("the schedule command refuses two modes, --plan with a mode and an unknown family before it touches the store, and the health sidecar role waits for a fleet store, then runs the watch with this machine until cancelled",scratch(async root=>{
 const lines:string[]=[];
 expect(await runHealthCliV1(root,["schedule","--now","--watch","--lang=en"],{},line=>lines.push(line))).toBe(2);
 expect(await runHealthCliV1(root,["schedule","--plan","--now","--lang=en"],{},line=>lines.push(line))).toBe(2);
 expect(await runHealthCliV1(root,["schedule","--now","--family=bench","--lang=en"],{},line=>lines.push(line))).toBe(2);
 expect(lines.at(-1)).toBe("Unknown family bench; known: "+Object.keys(readRustPolicyV1().families.passes).sort().join(", "));
 expect(await runHealthCliV1(root,["schedule","--now","--family=tests","--lang=en"],{},line=>lines.push(line))).toBe(1);
 expect(lines.at(-1)).toBe("This checkout has no fleet store, so there is nowhere to publish the record.");
 const control=new AbortController(),said:string[]=[],watched:string[]=[];let asked=0;
 await runHealth({root,environment:{},signal:control.signal,write:line=>said.push(line)},{
  machine:async()=>++asked===1?undefined:{origin:"g1-m05",store:join(root,"store")},
  wait:async()=>{},
  watch:async(request,ports)=>{watched.push(request.origin+" "+request.store);expect(ports.signal).toBe(control.signal);expect(ports.languages).toEqual(["en","de"]);control.abort();},
 });
 expect(said[0]).toContain("no fleet store yet");expect(watched).toEqual(["g1-m05 "+join(root,"store")]);expect(existsSync(join(root,"store"))).toBe(false);
}));

test("a job fault keeps the line that names the error and the last line, skipping stack frames and capacity notices, else the last three lines",()=>{
 expect(healthFaultV1("[capacity] waiting\nerror: Cannot find module \"x\" from \"/s/y.ts\"\n      at resolve (a.ts:1:2)\n      at <anonymous> ([eval]:256:1712)\nBun v1.4.2 (macOS arm64)\n")).toBe("error: Cannot find module \"x\" from \"/s/y.ts\" … Bun v1.4.2 (macOS arm64)");
 expect(healthFaultV1("one\ntwo\nthree\nfour\n")).toBe("two three four");
 expect(healthFaultV1("thread 'main' panicked at src/x.rs:1:1\n")).toBe("thread 'main' panicked at src/x.rs:1:1");
});
