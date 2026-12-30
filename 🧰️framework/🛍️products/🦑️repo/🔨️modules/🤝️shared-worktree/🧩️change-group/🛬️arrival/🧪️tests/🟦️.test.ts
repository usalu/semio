/** 🛬️ Arrivals on the hub: the shared vectors (played again by Python) and passes over a temporary store with real journals read by the journal index, a fake tool check and injected clocks.
 * @see ../🗄️pass/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {blobPathV1} from "../../../📒️journal/🟦️.ts";
import {arrivalJournalV1} from "../📒️journal/🟦️.ts";
import {arrivalGoneNamesV1,arrivalImportersV1} from "../🏃️check/📜️script.ts";
import {arrivalLostNamesV1,arrivalSuspiciousV1,arrivalVerdictV1,ARRIVAL_POLICY_V1} from "../🟦️.ts";
import {arrivalStateV1,arrivalPassV1,arrivalTakesV1,type ArrivalPortsV1,type ArrivalRowV1} from "../🗄️pass/🟦️.ts";
import {runArrivalV1} from "../🔌️adapters/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"arrival-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const read=(root:string,path:string):string=>readFileSync(join(root,path),"utf8");
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const settled=()=>new Promise(done=>setTimeout(done,5));
const CLOCK=1_800_000_000_000,OLD="export function a(){}\n",HEAD=`${OLD}export function readReceipt(){}\n`;

test("vectors and texts fit their schema and Python judges the vectors the same",()=>{
 expect([new Ajv({strict:false}).compile({$ref:"#/definitions/Vectors",definitions:schema.definitions})(fixture),Object.values(texts).every(row=>row.en!==""&&row.de!=="")]).toEqual([true,true]);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of fixture.suspicions)test(row.name,()=>{
 expect(arrivalSuspiciousV1({path:row.path,origin:row.origin,hub:"g1-server",operation:"put",sha256:row.sameContent?"a":"b",baseKnown:row.baseKnown,head:row.headOperation===null?undefined:{operation:row.headOperation,sha256:"a"},ignoreText:fixture.ignore})).toBe(row.expected);
});

for(const row of fixture.names)test(row.name,()=>{
 const found=row.headBaseKnown?arrivalLostNamesV1(row.headBase,row.head,row.put,row.neighbours):{added:0,lost:false};
 const gone=Object.entries(row.importers as Record<string,string[]>).filter(([,importers])=>importers.length>0).map(([name,importers])=>({name,importers,testsOnly:true}));
 expect({added:found.added,lost:found.lost,verdict:arrivalVerdictV1({gone,headBaseKnown:row.headBaseKnown,lost:found.lost,unchecked:false})}).toEqual(row.expected as never);
});

for(const row of fixture.breaks)test(row.name,()=>{
 expect(arrivalVerdictV1({after:row.after,before:row.before,gone:[],headBaseKnown:true,lost:false,unchecked:false})).toBe(row.expected as never);
});

test("importers are read from disk, files git does not know among them, and a search that runs out of time says so",async()=>{
 const root=temp();
 write(root,"a/x.ts","export const gone=1;\n");write(root,"a/🧪️tests/t.ts",'import {gone} from "../x";\n');write(root,"b/other.ts",'import {gone} from "./x.ts";\n');
 const published=["a/🧪️tests/t.ts","b/other.ts"];
 expect(await arrivalImportersV1(root,"a/x.ts",["gone"],published,10_000)).toEqual({importers:{gone:["a/🧪️tests/t.ts"]},complete:true});
 expect((await arrivalImportersV1(root,"a/x.ts",["gone"],published,-1)).complete).toBe(false);
},60_000);

function hub(){
 const root=temp(),store=temp(),logged:ArrivalRowV1[]=[],reports:string[]=[],told:{to:string;text:string}[]=[],checked:string[]=[];
 write(root,".gitignore","*.tmp\n");
 let number=0;
 const put=(origin:string,path:string,text:string|null,base:string|null,atMs:number,live=true):void=>{
  if(text!==null){const file=blobPathV1(store,sha(text));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const event=text===null?{version:1,hlc:`${atMs}-${String(number++).padStart(6,"0")}-${origin}`,path,operation:"delete",base}:{version:1,hlc:`${atMs}-${String(number++).padStart(6,"0")}-${origin}`,path,operation:"put",sha256:sha(text),bytes:text.length,executable:false,kind:"file",base};
  const file=join(store,"v1","origins",origin,"segments","000000000000.jsonl");mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify(event)}\n`);
  if(live&&text!==null)write(root,path,text);
 };
 const broken=new Map<string,string>();
 const importers:Record<string,string[]>={};
 const ports:ArrivalPortsV1={gone:async(path,head,put)=>({importers:Object.fromEntries(arrivalGoneNamesV1(path,Buffer.from(head).toString("utf8"),Buffer.from(put).toString("utf8")).map(name=>[name,importers[name]??[]])),complete:true}),root,store,origin:"g1-server",journal:arrivalJournalV1(store,1e15,()=>CLOCK),act:false,now:()=>CLOCK,
  reaches:path=>path.startsWith("tool/"),
  check:async(path,content)=>{checked.push(`${path} ${Buffer.from(content).toString().includes("readReceipt")?"with":"without"}`);const lacks=broken.get(path);return lacks!==undefined&&!Buffer.from(content).toString().includes(lacks)?[`missing-export ${path}`]:[];},
  log:row=>logged.push(row),report:async(path,en)=>{reports.push(en);return true;},notify:async(to,_,en)=>{told.push({to,text:en});return "sent";},second:(clock,files)=>{for(const[name,content]of Object.entries(files))write(root,`home/${clock}/${name}`,Buffer.from(content as Uint8Array).toString());return `home/${clock}`;}};
 const state=arrivalStateV1(root,CLOCK-3_600_000);
 const pass=async(ms:number,more:Partial<ArrivalPortsV1>={})=>{await arrivalPassV1({...ports,...more,now:()=>ms},state);await state.turn;await settled();await arrivalPassV1({...ports,...more,now:()=>ms},state);};
 const verdicts=()=>logged.map(row=>[row.path,row.verdict]);
 return{root,store,put,broken,importers,pass,logged,reports,told,checked,verdicts,state,ports};
}

test("flow-grant: the put that breaks the tools is reported with the earlier version and its two test files",async()=>{
 const h=hub(),path="tool/flow-grant/🟦️.ts",at=CLOCK-600_000;
 h.put("g1-m11",path,OLD,null,at-200_000);h.put("g1-m11",path,HEAD,sha(OLD),at-100_000);h.put("g1-m21","tool/flow-grant/🧪️tests/🔣️.json","{}\n",null,at-90_000);
 h.put("g1-m21",path,OLD+"export const z=1;\n",null,at);h.put("g1-m21","tool/flow-grant/🧪️tests/🔣️.json","{\"a\":1}\n",sha("{}\n"),at+66_000);h.put("g1-m21","tool/flow-grant/🧪️tests/🟦️.test.ts",'import "../🟦️.ts";\n',null,at+170_000);
 h.broken.set(path,"readReceipt");h.importers["readReceipt"]=["tool/use.ts"];
 await h.pass(CLOCK);
 const row=h.logged.findLast(found=>found.path===path)!;
 expect([row.verdict,row.sender,row.before,row.gone,row.findings,[...row.burst].sort(),h.reports.length,h.reports[0]!.includes(sha(HEAD)),h.told]).toEqual(["breaks-tools","g1-m21",sha(HEAD),[{name:"readReceipt",importers:["tool/use.ts"],testsOnly:false}],[`missing-export ${path}`],["tool/flow-grant/🧪️tests/🔣️.json","tool/flow-grant/🧪️tests/🟦️.test.ts"],1,true,[]]);
 await h.pass(CLOCK+20_000);
 expect([h.logged.filter(found=>found.path===path&&found.verdict!=="fine").length,h.reports.length]).toEqual([1,1]);
});

test("a gone export that only tests import, lost work of the head and a head without a base each have their verdict",async()=>{
 const h=hub(),base="const a=1;\n",head="const a=1;\nconst one=1,two=2,three=3;\n";
 for(const path of["s/exported.ts","s/lost.ts","s/unknown.ts"]){h.put("g1-m11",path,base,null,CLOCK-900_000);}
 h.put("g1-m11","s/exported.ts",`${base}export const gone=1;\n`,sha(base),CLOCK-800_000);h.put("g1-m11","s/lost.ts",head,sha(base),CLOCK-800_000);h.put("g1-m11","s/unknown.ts",head,null,CLOCK-800_000);
 h.importers["gone"]=["s/🧪️tests/t.ts"];
 for(const path of["s/exported.ts","s/lost.ts","s/unknown.ts"])h.put("g1-m21",path,base,null,CLOCK-200_000);
 await h.pass(CLOCK);
 expect(h.logged.find(row=>row.path==="s/unknown.ts"&&row.sender==="g1-m21")!.headBaseMissing).toBe("none-named");
 expect(h.logged.filter(row=>row.sender==="g1-m21").map(row=>[row.path,row.verdict,row.gone.map(found=>found.testsOnly)]).sort()).toEqual([["s/exported.ts","gone-export",[true]],["s/lost.ts","lost-names",[]],["s/unknown.ts","unknown",[]]]);
});

test("a check without an answer in its time ends as unchecked and the next one still runs",async()=>{
 const h=hub(),path="tool/a.ts",other="tool/b.ts";
 for(const name of[path,other]){h.put("g1-m11",name,OLD,null,CLOCK-900_000);h.put("g1-m21",name,"export const b=1;\n",null,CLOCK-200_000);}
 const more={checkMilliseconds:20,check:(name:string)=>name===path?new Promise<never>(()=>{}):Promise.resolve([])};
 await arrivalPassV1({...h.ports,...more},h.state);
 await new Promise(done=>setTimeout(done,200));
 await arrivalPassV1({...h.ports,...more},h.state);
 expect(h.logged.filter(row=>row.sender==="g1-m21").map(row=>[row.path,row.verdict])).toEqual([[path,"unchecked"],[other,"unknown"]]);
});

test("an arrival on a right base that breaks the tools is judged only after its set had a minute to complete",async()=>{
 const h=hub(),path="tool/a.ts";
 h.put("g1-m11",path,HEAD,null,CLOCK-600_000);h.put("g1-m21",path,OLD,sha(HEAD),CLOCK-30_000);
 h.broken.set(path,"readReceipt");
 await h.pass(CLOCK);
 expect([h.checked,h.logged]).toEqual([[],[]]);
 await h.pass(CLOCK+31_000);
 expect([h.verdicts(),h.reports.length]).toEqual([[[path,"breaks-tools"]],1]);
});

test("a set whose second half arrives within that minute is fine",async()=>{
 const h=hub(),path="tool/a.ts";
 h.put("g1-m11",path,HEAD,null,CLOCK-600_000);h.put("g1-m21",path,OLD,sha(HEAD),CLOCK-30_000);
 h.broken.set(path,"readReceipt");
 await h.pass(CLOCK);
 h.broken.clear();
 await h.pass(CLOCK+31_000);
 expect([h.verdicts(),h.reports]).toEqual([[[path,"fine"]],[]]);
});

test("of two arrivals only the one that brings the finding is blamed",async()=>{
 const h=hub();
 h.put("g1-m11","tool/a.ts",HEAD,null,CLOCK-600_000);h.put("g1-m11","tool/b.ts",HEAD,null,CLOCK-600_000);
 h.put("g1-m21","tool/a.ts",`${HEAD}export const more=1;\n`,null,CLOCK-200_000);h.put("g1-m21","tool/b.ts",OLD,null,CLOCK-200_000);
 h.broken.set("tool/b.ts","readReceipt");
 await h.pass(CLOCK);
 expect(h.verdicts().filter(row=>row[1]==="breaks-tools")).toEqual([["tool/b.ts","breaks-tools"]]);
});

test("acting keeps both versions and writes the earlier head over exactly the judged bytes; a reserved path and a moved live file stay",async()=>{
 const h=hub(),path="tool/a.ts",moved="tool/m.ts",reserved="tool/r.ts";
 for(const name of[path,moved,reserved]){h.put("g1-m11",name,HEAD,null,CLOCK-600_000);h.put("g1-m21",name,OLD,null,CLOCK-200_000);h.broken.set(name,"readReceipt");}
 write(h.root,moved,"newer\n");
 await h.pass(CLOCK,{act:true,reserved:name=>name===reserved});
 const clock=h.logged.findLast(row=>row.path===path)!.hlc;
 expect([read(h.root,path),read(h.root,moved),read(h.root,reserved),read(h.root,`home/${clock}/head`),read(h.root,`home/${clock}/put`),read(h.root,`.cache/f/groups/arrival/${clock}/put`),h.told.map(row=>row.to),h.reports.length]).toEqual([HEAD,"newer\n",OLD,HEAD,OLD,OLD,["g1-m21","g1-m21","g1-m21"],3]);
});

test("the pass on a server writes its sign of life, says so once and leaves with the signal; the switch asks for act",async()=>{
 const root=temp(),said:string[]=[],stop=new AbortController();
 write(root,".cache/f/machine.json",JSON.stringify({originId:"t1-server",storeRoot:temp()}));
 await runArrivalV1(root,stop.signal,line=>{said.push(line.en,line.de);stop.abort();});
 const beat=JSON.parse(read(root,"🗑️generated/arrival/t1-server.beat.json"));
 expect([beat.passes,beat.mode,beat.error,said.length,arrivalTakesV1(root)]).toEqual([1,"observe",null,2,false]);
 write(root,ARRIVAL_POLICY_V1.switchPath,'{"mode":"act"}');expect(arrivalTakesV1(root)).toBe(true);
},30_000);
