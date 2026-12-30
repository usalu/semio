/** 🧪️ Lost lines: the verdicts, the whole-store audit with the true predecessor, the findings fold, and the burst of a machine that was away for days. The Python oracle plays the same vectors.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {droppedLinesV1} from "../../../🎣️tiers/🟦️.ts";
import type {JournalPutV1} from "../../📇️journal-index/🟦️.ts";
import {auditStoreV1,foldLostLinesV1,lostEventsV1,lostVerdictV1,type LostEventV1,type LostRowV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import verdicts from "./🧫️fixtures/⚖️verdicts.json";
import stores from "./🧫️fixtures/🏪️stores.json";
import burst from "./🧫️fixtures/🧳️burst.json";

type Put=readonly [number,string,string,string|null];
type Segment=Readonly<{file:string;ageMs?:number;puts:readonly Put[]}>;

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"lost-lines-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const validVerdict=new Ajv({strict:false}).compile(schema.definitions.Verdict),validEvent=new Ajv({strict:false}).compile(schema.definitions.Event);
const put=(hlc:string,content:string,base:string|null):JournalPutV1=>({hlc,origin:hlc.slice(21),operation:"put",sha256:content,base});

/** 🏪️ Writes a store of journals and blobs. */
function seed(segments:readonly Segment[],contents:ReadonlyMap<string,string>,nowMs:number):string{
 const store=temp(),write=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 for(const text of contents.values())write(join(store,"v1","blobs",sha(text).slice(0,2),sha(text)),text);
 for(const segment of segments){
  const origin=segment.file.split("/")[0]!,file=join(store,"v1","origins",segment.file);
  write(file,segment.puts.map(([offset,path,content,base])=>`${JSON.stringify({version:1,hlc:`${nowMs+offset}-000000-${origin}`,operation:"put",path,sha256:sha(contents.get(content)!),bytes:1,executable:false,kind:"file",base:base===null?null:sha(contents.get(base)!)})}\n`).join(""));
  const time=(nowMs-(segment.ageMs??0))/1000;
  utimesSync(file,time,time);
 }
 return store;
}

test("every verdict vector",()=>{
 const content=verdicts.texts as Record<string,string>;
 for(const row of verdicts.cases as readonly {name:string;base:string|null;prior:string|null;own:string;head:string|null;gone?:string[];journaled?:boolean;expect:object}[]){
  const hash=(name:string|null)=>name===null?null:sha(content[name]!),gone=new Set((row.gone??[]).map(hash));
  const blobs=new Map(Object.values(content).map(text=>[sha(text),new TextEncoder().encode(text)]));
  const prior:JournalPutV1={hlc:"1800000000000-000000-a",origin:"a",operation:row.prior===null?"delete":"put",sha256:hash(row.prior),base:null};
  const verdict=lostVerdictV1(put("1800000000001-000000-b",hash(row.own)!,hash(row.base)),prior,hash(row.head),wanted=>gone.has(wanted)?undefined:blobs.get(wanted),row.journaled);
  expect([row.name,verdict]).toEqual([row.name,row.expect as typeof verdict]);
  expect([row.name,validVerdict(verdict)]).toEqual([row.name,true]);
  if(verdict.kind==="lost")expect(verdict.dropped).toBe(droppedLinesV1(content[row.base??""]??"",content[row.prior!]!,content[row.own]!));
 }
});

test("the audit of a store takes the true predecessor, however old its segment is",async()=>{
 const contents=new Map(Object.entries(stores.texts));
 for(const row of stores.cases){
  const store=seed(row.segments as unknown as Segment[],contents,stores.nowMs),{rows,complete}=await auditStoreV1(store,{sinceMs:stores.nowMs-10_000});
  expect([row.name,complete,rows.map(found=>({path:found.path,origin:found.put.origin,verdict:found.verdict}))]).toEqual([row.name,true,row.expect as never]);
 }
});

test("a machine that was away for days and then publishes 1,188 files",async()=>{
 const contents=new Map<string,string>(),peers:Segment[]=[],old:Put[]=[],fresh:Put[]=[],burstPuts:Put[]=[],day=86_400_000,away=burst.origin;
 const version=(name:string,text:string)=>{contents.set(name,text);return name;};
 let at=0;
 const own=new Map<string,string>(),publish=(path:string,content:string,base:string)=>{own.set(path,content);burstPuts.push([-1_000_000+ ++at,path,content,base]);};
 const known=(list:Put[],path:string,gap:number)=>{
  const current=version(`${path}@1`,`content of ${path}\n`);
  list.push([-1_000_000-gap*1000,path,current,null]);
  publish(path,version(`${path}@2`,`content of ${path}\nedited by ${away}\n`),current);
 };
 for(const [path,gap] of burst.old as [string,number][])known(old,path,gap);
 for(const path of burst.current)known(fresh,path,60);
 const restores:(()=>void)[]=[];
 for(const [path,added,missing,gap] of burst.stale as [string,number,number,number][]){
  const lines=Array.from({length:added},(_,line)=>`added ${line} to ${path}`),seen=version(`${path}@0`,`content of ${path}\n`),theirs=version(`${path}@1`,[`content of ${path}`,...lines,""].join("\n"));
  old.push([-1_000_000-7*day,path,seen,null]);fresh.push([-1_000_000-gap*1000,path,theirs,seen]);
  publish(path,version(`${path}@2`,`content of ${path}\nedited by ${away}\n`),seen);
  if(added>missing)restores.push(()=>publish(path,version(`${path}@4`,[`content of ${path}`,`edited by ${away}`,...lines.slice(missing),""].join("\n")),own.get(path)!));
 }
 for(const path of burst.again)publish(path,version(`${path}@3`,`content of ${path}\nedited twice\n`),own.get(path)!);
 expect(burstPuts.length).toBe(burst.puts);
 for(const restore of restores)restore();
 peers.push({file:"old/segments/000000000000.jsonl",ageMs:7*day,puts:old},{file:"peer/segments/000000000003.jsonl",puts:fresh},{file:`${away}/segments/000000000000.jsonl`,puts:burstPuts});
 const store=seed(peers,contents,stores.nowMs),{rows}=await auditStoreV1(store,{sinceMs:stores.nowMs-1_100_000});
 const lost=rows.filter(row=>row.verdict.kind==="lost");
 expect([rows.length,lost.length,rows.filter(row=>row.verdict.kind==="merged").length]).toEqual([11,9,2]);
 expect(lost.reduce((sum,row)=>sum+(row.verdict.kind==="lost"?row.verdict.lines.length:0),0)).toBe(80);
 expect(rows.map(row=>row.path).sort()).toEqual(burst.stale.map(row=>row[0] as string).sort());
},30_000);

test("findings are one per path and hlc, and a later put that brings the lines back settles them",()=>{
 const own=put("1800000000001-000000-b","b".repeat(64),null),prior=put("1800000000000-000000-a","a".repeat(64),null);
 const row=(verdict:LostRowV1["verdict"]):LostRowV1=>({path:"f",put:own,prior,head:own,verdict});
 const lost=row({kind:"lost",dropped:1,lines:["added first"],merge:"clean"});
 const log:LostEventV1[]=[...lostEventsV1(new Map(),[lost],1)];
 expect(lostEventsV1(foldLostLinesV1(log),[lost],2)).toEqual([]);
 expect(lostEventsV1(foldLostLinesV1(log),[row({kind:"unknown",reason:"blob-missing"})],2)).toEqual([]);
 expect([...foldLostLinesV1(log).values()].map(finding=>finding.lines)).toEqual([["added first"]]);
 log.push(...lostEventsV1(foldLostLinesV1(log),[row({kind:"merged",dropped:1,merge:"clean"})],3));
 expect([log.map(event=>event.event),foldLostLinesV1(log).size,log.map(event=>validEvent(event))]).toEqual([["lines-lost","lines-settled"],0,[true,true]]);
});

test("every text is there in English and German",()=>{
 expect(Object.values(texts).filter(text=>!text.en||!text.de)).toEqual([]);
});

test("the script reads only, in the language it is given",async()=>{
 const contents=new Map(Object.entries(stores.texts)),now=Date.now(),store=seed(stores.cases[2]!.segments as unknown as Segment[],contents,now),script=join(import.meta.dir,"..","📜️script.ts");
 const run=(...args:string[])=>Bun.spawnSync([process.execPath,script,`--store=${store}`,...args],{stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_LANGUAGE:""}});
 expect(run().exitCode).toBe(2);
 expect(run("--language=de").stdout.toString()).toContain("two added");
 const json=JSON.parse(run("--language=en","--json").stdout.toString()) as {findings:{path:string}[]};
 expect(json.findings.map(finding=>finding.path)).toEqual(["f"]);
});

test("the python oracle judges the same",()=>{
 const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdout:"pipe",stderr:"pipe"});
 expect([run.stderr.toString(),run.exitCode]).toEqual(["",0]);
});
