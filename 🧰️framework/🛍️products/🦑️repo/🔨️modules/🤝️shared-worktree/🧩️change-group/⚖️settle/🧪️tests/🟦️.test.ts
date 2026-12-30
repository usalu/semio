/** ⚖️ Settling held saves before the daemon applies them by age: the shared vectors (played again by Python) and passes over a temporary checkout and store with injected clocks.
 * @see ../🗄️pass/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {takeAuthorityRequestsV1} from "../../../🔁️replica/🏛️authority/🟨️.mjs";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {blobPathV1} from "../../../📒️journal/🟦️.ts";
import {settlePlanV1,settleVerdictV1,SETTLE_POLICY_V1} from "../🟦️.ts";
import {changeGuardV1} from "../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🛡️guard/🟦️.ts";
import {settleDefinitionsV1} from "../🔬️parser/🟦️.ts";
import {runSettleV1,settleReportV1} from "../🔌️adapters/🟦️.ts";
import {settleStateV1,settleTurnV1,settleTakesV1,type SettlePortsV1} from "../🗄️pass/🟦️.ts";
import {Blockers} from "../../../../🚧️blockers/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"settle-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const read=(root:string,path:string):string=>readFileSync(join(root,path),"utf8");
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const bytes=(text:string|null)=>text===null?undefined:new TextEncoder().encode(text);

test("vectors and texts fit their schema and Python judges the vectors the same",()=>{
 expect([new Ajv({strict:false}).compile({$ref:"#/definitions/Vectors",definitions:schema.definitions})(fixture),Object.values(texts).every(row=>row.en!==""&&row.de!=="")]).toEqual([true,true]);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,()=>{
 const tree=(row as {tree?:Record<string,string>}).tree;
 const found=settleVerdictV1({path:row.path,base:bytes(row.base),live:bytes(row.live),save:bytes(row.save),ageMs:row.ageMs,ignoreText:fixture.ignore,tree:{text:path=>tree?.[path]}},settleDefinitionsV1);
 expect({verdict:found.verdict,reason:found.reason}).toEqual(row.expected as never);
 const merged=(row as {merged?:string}).merged;
 if(merged!==undefined)expect(new TextDecoder().decode(found.merged)).toBe(merged);
});

const HEAD="export const a=1;\n\nexport const b=2;\n\nexport const c=3;\n\nexport const d=4;\n\nexport const e=5;\n",CLOCK=1_800_000_000_000;

function hub(){
 const root=temp(),store=temp(),logged:{path:string;verdict:string;reason:string;planned:string|null;due:string;base:string|null;live:string|null;save:string;origin:string;adds?:{live:readonly string[];save:readonly string[]}}[]=[],told:{to:string;key:string}[]=[],reports:string[]=[],english:string[]=[];
 let reachable=true;
 write(root,".gitignore","*.tmp\n");
 const blob=(text:string):string=>{const file=blobPathV1(store,sha(text));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return sha(text);};
 const holds:{path:string;sha256:string;hlc:string}[]=[];
 const hold=(path:string,base:string|null,save:string,at=CLOCK,origin="g1-m18"):void=>{
  const hlc=`${at}-000000-${origin}`;
  holds.push({path,sha256:blob(save),hlc});
  appendFileSync(join(root,".cache","f","held-stale.jsonl"),`${JSON.stringify({version:1,path,sha256:sha(save),...base===null?{}:{base:blob(base)},head:sha("head"),hlc,origin,reason:"stale-writer",wallMs:at})}\n`);
  write(root,".cache/f/boot/stale-holds.json",JSON.stringify({holds}));
 };
 mkdirSync(join(root,".cache","f"),{recursive:true});
 const home=temp();let writable=true;
 const second:SettlePortsV1["second"]=(clock,files)=>{if(!writable)throw new Error("read only");for(const[name,content]of Object.entries(files))write(home,`${clock}/${name}`,Buffer.from(content as Uint8Array).toString("utf8"));return join(home,clock);};
 const ports:SettlePortsV1={root,store,second,definitions:settleDefinitionsV1,facts:typescriptFactsV1,take:true,now:()=>CLOCK+1_500_000,log:row=>logged.push(row),report:async(path,en)=>{reports.push(path);english.push(en);return true;},notify:async(to,key)=>{if(!reachable)return "unreachable";told.push({to,key});return "sent";}};
 const state=settleStateV1(root);
 const turn=(more:Partial<SettlePortsV1>={},held=state)=>settleTurnV1({...ports,...more},held);
 let drained=CLOCK+1_000_000;
 const requests=(at=0)=>takeAuthorityRequestsV1(root,drained=Math.max(drained+10_000,at+10_000),50);
 return{root,store,home,hold,holds,turn,logged,told,reports,english,requests,write:(value:boolean)=>{writable=value;},state,reach:(value:boolean)=>{reachable=value;},unhold:()=>write(root,".cache/f/boot/stale-holds.json",JSON.stringify({holds:[]}))};
}

for(const row of fixture.timing)test(row.name,()=>{
 const plan=settlePlanV1(row.verdict as never,CLOCK,CLOCK+row.ageMs);
 expect({now:plan.now,plannedAgeMs:plan.atMs-CLOCK}).toEqual(row.expected);
});

for(const row of fixture.scenarios)test(row.name,async()=>{
 const h=hub(),live=HEAD.replace("c=3","c=30"),saves={A:HEAD.replace("c=3","c=33"),B:HEAD.replace("c=3","c=34")},clocks={A:CLOCK,B:CLOCK+3_600_000};
 write(h.root,"s/x.ts",live);
 h.hold("s/x.ts",HEAD,saves.A,clocks.A);h.hold("s/x.ts",HEAD,saves.B,clocks.B);
 const listed=[...h.holds],nameOf=(value:string)=>value===sha(saves.A)?"A":"B";
 for(const step of row.steps){
  write(h.root,".cache/f/boot/stale-holds.json",JSON.stringify({holds:listed.filter(hold=>step.holds.includes(nameOf(hold.sha256)))}));
  h.reach(step.reach);h.write(step.writable);
  const before=[h.told.length,h.english.length];
  await h.turn({now:()=>CLOCK+step.ageMs},settleStateV1(h.root));
  const told=h.told.slice(before[0]).map(found=>found.key===keyOf(saves.A)?"A":"B");
  const reports=h.english.slice(before[1]).map(text=>text.includes("could not be told")?"unreachable":"second");
  expect({asked:h.requests(CLOCK+step.ageMs).map(found=>nameOf(found.base)),told,reports}).toEqual(step.expected as never);
 }
},30_000);

const keyOf=(save:string)=>`settle-${sha(`s/x.ts\0${sha(save)}`).slice(0,24)}`;

test("a contained save is answered by publishing live's text again, once until the retry time, and the log says the author's file is replaced",async()=>{
 const h=hub(),live=HEAD.replace("a=1","a=10");
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,HEAD);
 await h.turn();await h.turn();
 expect([read(h.root,"s/x.ts"),h.requests().map(row=>[row.path,row.sha256,row.base,row.origin]),h.logged.map(row=>[row.verdict,row.reason,row.planned]),h.told]).toEqual([live,[["s/x.ts",sha(live),sha(HEAD),"g1-m18"]],[["contained","live-holds-it-and-replaces-the-authors-file",new Date(CLOCK+1_500_000).toISOString()]],[]]);
 await h.turn({now:()=>CLOCK+1_500_000+SETTLE_POLICY_V1.retryMilliseconds},settleStateV1(h.root));
 expect(h.requests().length).toBe(1);
});

for(const row of fixture.needs)test(row.name,async()=>{
 const h=hub(),written:string[]=[];
 for(const[path,text]of Object.entries(row.live as unknown as Record<string,string>))write(h.root,path,text);
 for(const held of row.holds)h.hold(held.path,held.base,held.save);
 const holds=[...h.holds];
 for(const step of row.steps){
  for(const[path,text]of Object.entries(((step as {arrive?:Record<string,string>}).arrive)??{}))write(h.root,path,text);
  write(h.root,".cache/f/boot/stale-holds.json",JSON.stringify({holds:holds.filter(held=>!written.includes(holdsPath(held)))}));
  const before=written.length;
  await h.turn({now:()=>CLOCK+step.ageMs,written:path=>written.push(path)});
  const verdicts=Object.fromEntries(h.logged.map(found=>[found.path,found.verdict]));
  expect({verdicts,written:written.slice(before)}).toEqual({verdicts:step.verdicts as Record<string,string>,written:step.written});
 }
});

const holdsPath=(held:{path:string}):string=>held.path;

test("changeGuardV1 of the sidecar on a machine that is no server changes nothing in the store, the shared tree or the settle folders, and writes no new file while the courier is off",async()=>{
 const root=temp(),store=temp(),stop=new AbortController(),said:string[]=[];
 write(root,".cache/f/machine.json",JSON.stringify({originId:"g1-m99",storeRoot:store}));write(root,"a/x.ts","export {};\n");
 const listing=(folder:string):string[]=>readdirSync(folder,{recursive:true}).map(String).map(path=>path.replaceAll("\\","/")).sort();
 const before=[listing(root),listing(store)],texts=[read(root,"a/x.ts"),read(root,".cache/f/machine.json")];
 const run=changeGuardV1({root,signal:stop.signal,write:(line:string)=>said.push(line),environment:{}} as never);
 await new Promise(done=>setTimeout(done,5000));
 stop.abort();await run;
 expect([listing(root).filter(path=>!before[0]!.includes(path)),before[0]!.filter(path=>!listing(root).includes(path)),listing(store),[read(root,"a/x.ts"),read(root,".cache/f/machine.json")],said.filter(line=>/stopped|beendet|^settle/u.test(line))]).toEqual([[],[],before[1],texts,[]]);
},60_000);

test("a clean merge is written over exactly the judged text and every version is kept",async()=>{
 const h=hub(),live=HEAD.replace("a=1","a=10"),save=HEAD.replace("e=5","e=50");
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,save);
 await h.turn();
 const kept=join(h.root,".cache","f","groups","settled",`${CLOCK}-000000-g1-m18`);
 expect([read(h.root,"s/x.ts"),["base","live","save"].map(name=>readFileSync(join(kept,name),"utf8")),readdirSync(join(h.root,"s"))]).toEqual([live.replace("e=5","e=50"),[HEAD,live,save],["x.ts"]]);
});

test("live that changes between the verdict and the write is left alone and judged again",async()=>{
 const h=hub(),live=HEAD.replace("a=1","a=10"),newer=HEAD.replace("c=3","c=30");
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,HEAD.replace("e=5","e=50"));
 await h.turn({beforeWrite:()=>write(h.root,"s/x.ts",newer)});
 expect(read(h.root,"s/x.ts")).toBe(newer);
 await h.turn();
 expect(read(h.root,"s/x.ts")).toBe(newer.replace("e=5","e=50"));
});

test("a conflict is parked: the author is told with both checksums, both folders hold the versions, and live is asserted only shortly before the due time",async()=>{
 const h=hub(),live=HEAD.replace("c=3","c=30"),save=HEAD.replace("c=3","c=33"),notices:string[]=[];
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,save);h.hold("s/x.ts",HEAD,save,CLOCK+1);
 await h.turn({notify:async(_,__,en)=>{notices.push(en);return "sent";}});
 const clock=`${CLOCK}-000000-g1-m18`;
 expect([read(h.root,"s/x.ts"),h.requests(),notices.length,notices[0]!.includes(sha(save))&&notices[0]!.includes(sha(live))&&notices[0]!.includes("s/x.ts")&&notices[0]!.includes(new Date(CLOCK+SETTLE_POLICY_V1.dueMilliseconds).toISOString())&&notices[0]!.includes(join(h.home,clock)),read(h.home,`${clock}/save`),read(h.root,`.cache/f/groups/settled/${clock}/live`)]).toEqual([live,[],1,true,save,live]);
 await h.turn({now:()=>CLOCK+SETTLE_POLICY_V1.dueMilliseconds-SETTLE_POLICY_V1.parkBeforeDueMilliseconds+1},settleStateV1(h.root));
 expect(h.requests(CLOCK+SETTLE_POLICY_V1.dueMilliseconds).map(row=>row.sha256)).toEqual([sha(live),sha(live)]);
});

test("an observing pass writes each verdict down once and does nothing",async()=>{
 const h=hub(),live=HEAD.replace("a=1","a=10");
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,HEAD.replace("e=5","e=50"));
 await h.turn({take:false});await h.turn({take:false});
 expect([read(h.root,"s/x.ts"),h.requests(),h.logged.map(row=>row.verdict),existsSync(join(h.root,".cache","f","groups"))&&existsSync(join(h.root,".cache","f","groups","settled",`${CLOCK}-000000-g1-m18`))]).toEqual([live,[],["merge"],false]);
});

test("the ledger is read from where it was left, and a torn last row waits",async()=>{
 const h=hub();
 write(h.root,"s/x.ts",HEAD);h.hold("s/x.ts",HEAD,HEAD.replace("e=5","e=50"));
 const file=join(h.root,".cache","f","held-stale.jsonl"),row=readFileSync(file,"utf8");
 writeFileSync(file,row.slice(0,40));
 await h.turn({take:false});
 appendFileSync(file,row.slice(40));
 await h.turn({take:false});
 expect(h.logged.map(found=>found.reason)).toEqual(["no-base","clean"]);
});

test("a reserved file is never written or asked for: versions kept, a report at once and again an hour before it is due",async()=>{
 const h=hub(),path=SETTLE_POLICY_V1.reservedPaths[0]!,live=HEAD.replace("a=1","a=10");
 write(h.root,path,live);h.hold(path,HEAD,HEAD.replace("e=5","e=50"));
 await h.turn();await h.turn();
 expect([read(h.root,path),h.requests(),h.reports,h.logged.map(row=>row.verdict),readdirSync(join(h.root,".cache","f","groups","settled",`${CLOCK}-000000-g1-m18`)).sort()]).toEqual([live,[],[path],["reserved"],["base","live","path","save"]]);
 const late={now:()=>CLOCK+SETTLE_POLICY_V1.dueMilliseconds-SETTLE_POLICY_V1.lastReportMilliseconds};
 await h.turn(late,settleStateV1(h.root));await h.turn(late,settleStateV1(h.root));
 expect(h.reports).toEqual([path,path]);
});

test("a logged merge can be checked by hand: due time, author, checksums and the lines each side adds",async()=>{
 const h=hub(),live=HEAD.replace("a=1","a=10"),save=HEAD.replace("e=5","e=50");
 write(h.root,"s/x.ts",live);h.hold("s/x.ts",HEAD,save);
 await h.turn({take:false});
 const{path,origin,verdict,due,base,save:kept,adds}=h.logged[0]!;
 expect([path,origin,verdict,due,base,h.logged[0]!.live,kept,adds]).toEqual(["s/x.ts","g1-m18","merge",new Date(CLOCK+SETTLE_POLICY_V1.dueMilliseconds).toISOString(),sha(HEAD),sha(live),sha(save),{live:["export const a=10;"],save:["export const e=50;"]}]);
});

test("the switch file asks for settle, anything else observes",()=>{
 const root=temp(),path=SETTLE_POLICY_V1.switchPath;
 expect(settleTakesV1(root)).toBe(false);
 write(root,path,'{"mode":"settle"}');expect(settleTakesV1(root)).toBe(true);
 write(root,path,"{");expect(settleTakesV1(root)).toBe(false);
});

test("the pass on a server writes its sign of life after the first pass, says so once and leaves with the signal",async()=>{
 const root=mkdtempSync(join(tmpdir(),"settle-beat-")),said:string[]=[],stop=new AbortController();
 try{
  mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"t1-server",storeRoot:join(root,"store")}));
  const running=runSettleV1(root,stop.signal,line=>{said.push(line.en,line.de);stop.abort();});
  await running;
  const beat=JSON.parse(readFileSync(join(root,"🗑️generated","settle","t1-server.beat.json"),"utf8"));
  expect([beat.version,beat.passes,beat.mode,beat.error,said.length]).toEqual([1,1,"observe",null,2]);
 }finally{rmSync(root,{recursive:true,force:true});}
},20_000);

test("the real blocker module takes the report of a reserved file, with a very long path too",()=>{
 const root=mkdtempSync(join(tmpdir(),"settle-report-"));
 try{for(const path of ["🏗️build/✋️holds/🔣️.json","a/".repeat(120)+"b.ts"])expect(new Blockers(root,"t1-server").report(settleReportV1(path,"waits","wartet")).blocker.status).toBe("open");}
 finally{rmSync(root,{recursive:true,force:true});}
});
