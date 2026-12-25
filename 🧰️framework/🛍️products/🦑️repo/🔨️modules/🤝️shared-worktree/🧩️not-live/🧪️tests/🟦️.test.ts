/** 🧪️ Edits that are not live: the fixture and a Python oracle agree, the log is read by its bounded tail, a path is reported and noted once, and a path that is live again is settled.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Blockers} from "../../../🚧️blockers/🟦️.ts";
import {appendEventsV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {createNotLiveReporterV1,liveDigestV1,NOT_LIVE_POLICY_V1,notLiveNoteV1,notLiveReporterV1,notLiveRequestV1,notLiveTurnV1,notLiveV1,parseHeldRowsV1,readTailV1,realNotLivePortsV1,runNotLiveTurnV1,type HeldRowV1,type LaterPutV1,type NotLivePortsV1,type NotLiveStateV1,type NotLiveV1} from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const rows=fixture.rows as HeldRowV1[],live=fixture.live as Record<string,string|null>,expected=fixture.expected as NotLiveV1[],puts=fixture.puts as LaterPutV1[],now=fixture.nowMs;
const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"not-live-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const log=(held:readonly HeldRowV1[])=>held.map(row=>JSON.stringify(row)+"\n").join("");
const validator=(name:string)=>new Ajv({strict:false}).compile({$ref:`#/definitions/${name}`,definitions:schema.definitions});

function fake(){
 const seen={text:log(rows),live:{...live},state:{version:1,open:{},settled:{}} as NotLiveStateV1,puts:[...puts],now,reports:[] as string[],resolved:[] as string[],sent:[] as {to:string;key:string;en:string}[],unreachable:new Set<string>()};
 const ports:NotLivePortsV1={tail:()=>seen.text,live:path=>seen.live[path]??null,puts:async()=>seen.puts,now:()=>seen.now,load:()=>structuredClone(seen.state),save:state=>{seen.state=structuredClone(state);},report:request=>{seen.reports.push(request.summary);return `b-${seen.reports.length}`;},resolve:blocker=>{seen.resolved.push(blocker);},send:async(to,key,en)=>{if(seen.unreachable.has(to))return "unreachable";seen.sent.push({to,key,en});return "sent";}};
 return {seen,ports};
}

describe("not live",()=>{
 test("the fixture follows the schema and yields its findings",()=>{
  const row=validator("HeldRow"),entry=validator("NotLive");
  for(const each of rows)expect(row(each)).toBe(true);
  for(const each of expected)expect(entry(each)).toBe(true);
  expect(notLiveV1(parseHeldRowsV1(log(rows)),path=>live[path]??null,now,puts)).toEqual(expected);
 });
 test("the Python oracle computes the same",()=>{
  const run=spawnSync(Bun.which("python3")??"python",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("../🧫️fixtures/🔣️.json",import.meta.url))],{encoding:"utf8"});
  expect(JSON.parse(run.stdout)).toEqual(expected);
 });
 test("only the bounded tail is read and a partial first line is skipped",()=>{
  const file=join(temp(),"held.jsonl"),text=log(rows),last=log(rows.slice(-2));
  writeFileSync(file,text);
  expect(readTailV1(file,Buffer.byteLength(last))).toBe(last);
  expect(readTailV1(file,Buffer.byteLength(last)+10)).toBe(last);
  expect(readTailV1(file,Buffer.byteLength(last)-1)).toBe(log(rows.slice(-1)));
  expect(readTailV1(file,Buffer.byteLength(text)+100)).toBe(text);
  expect(readTailV1(join(temp(),"missing"))).toBe("");
  expect(parseHeldRowsV1(`{"torn\n${last}{"version":1`)).toHaveLength(2);
 });
 const settle=async(ports:NotLivePortsV1)=>{for(let turn=0;turn<expected.length;turn++)await notLiveTurnV1(ports);};
 test("a path is reported and noted once per hlc, a few per turn, and an unreachable author is retried",async()=>{
  const {seen,ports}=fake();seen.unreachable.add("g1-m21");
  expect(await notLiveTurnV1(ports)).toEqual({open:expected.length,reported:NOT_LIVE_POLICY_V1.maximumReportsPerTurn,notes:NOT_LIVE_POLICY_V1.maximumNotesPerTurn,settled:0,failed:0});
  expect(validator("State")(seen.state)).toBe(true);
  await settle(ports);
  expect(seen.reports).toHaveLength(expected.length);
  expect(seen.sent.map(note=>note.to)).not.toContain("g1-m21");
  seen.unreachable.clear();
  expect(await notLiveTurnV1(ports)).toMatchObject({reported:0,notes:1});
  expect(await notLiveTurnV1(ports)).toMatchObject({reported:0,notes:0});
  expect(seen.sent.map(note=>note.to).sort()).toEqual([...new Set(expected.map(entry=>entry.origin))].sort());
  seen.text+=log([{...rows[0]!,wallMs:now,hlc:"0000000000090-000000-g1-m21"}]);
  expect(await notLiveTurnV1(ports)).toMatchObject({reported:1,notes:1});
  expect(new Set(seen.sent.map(note=>note.key)).size).toBe(seen.sent.length);
 });
 test("an open path survives leaving the tail and its age, is settled once live or moved on and does not come back",async()=>{
  const {seen,ports}=fake();await settle(ports);
  seen.text="";seen.now+=NOT_LIVE_POLICY_V1.maximumAgeMilliseconds;seen.puts=[];
  expect(await notLiveTurnV1(ports)).toMatchObject({open:expected.length,settled:0});
  seen.text=log(rows);seen.live["a/Cargo.toml"]=rows[0]!.sha256;seen.puts=[{origin:"g1-m02",path:"moved.ts",hlc:"0000000000099-000000-g1-m02",sha256:"9".repeat(64)}];
  expect(await notLiveTurnV1(ports)).toMatchObject({open:expected.length-2,settled:2});
  expect(seen.resolved).toHaveLength(2);
  seen.live["a/Cargo.toml"]="f".repeat(64);seen.puts=[];
  expect(await notLiveTurnV1(ports)).toMatchObject({open:expected.length-2,reported:0,notes:0});
 });
 test("an old refusal is not reported",async()=>{
  const {seen,ports}=fake();seen.now+=NOT_LIVE_POLICY_V1.maximumAgeMilliseconds;
  expect(await notLiveTurnV1(ports)).toEqual({open:0,reported:0,notes:0,settled:0,failed:0});
 });
 test("texts name the file, the versions and both languages within one message",()=>{
  const many=Array.from({length:40},(_,index)=>({...expected[0]!,path:`${"long/".repeat(48)}${index}`})),note=notLiveNoteV1(many);
  expect(note.en.length+note.de.length+1).toBeLessThanOrEqual(NOT_LIVE_POLICY_V1.maximumNoteCharacters);
  expect(note.entries.length).toBeGreaterThan(0);
  const one=notLiveNoteV1([expected[0]!]);
  for(const part of ["a/Cargo.toml",expected[0]!.sha256.slice(0,12),expected[0]!.winner.sha256.slice(0,12)]){expect(one.en).toContain(part);expect(one.de).toContain(part);}
  expect(notLiveRequestV1(expected[0]!).detail).not.toMatch(/\{\w+\}/u);
 });
 test("the real effects publish one blocker per path on the relay only and resolve it once live or moved on",async()=>{
  const root=temp(),store=temp(),wall=Date.now()-120_000,sha=(text:string)=>createHash("sha256").update(text).digest("hex"),paths=["a/flow/Cargo.toml","a/flow/flow/Cargo.toml"];
  const hlc=(offset:number)=>`${wall+offset}-000000-g1-m21`;
  const put=(offset:number,path:string):FleetEventV1=>({version:1,hlc:hlc(offset),operation:"put",path,sha256:sha(`${offset}`),bytes:1,executable:false,kind:"file",base:null});
  mkdirSync(join(root,".cache","f"),{recursive:true});
  for(const path of paths){mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),"winner");}
  writeFileSync(join(root,".cache","f","held-stale.jsonl"),log(paths.map(path=>({...rows[0]!,wallMs:wall,hlc:hlc(0),path,sha256:sha("mine"),head:sha("winner")}))));
  expect(liveDigestV1(root,paths[0]!)).toBe(sha("winner"));
  expect(notLiveReporterV1({originId:"g1-server",group:"g1"})).toBe(true);
  expect(notLiveReporterV1({originId:"g1-m01",group:"g1"})).toBe(false);
  const machine=(originId:string)=>writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId,groupId:"g1",storeRoot:store}));
  const list=()=>new Blockers(root,"g1-server").list({},Date.now()).blockers,signal=new AbortController().signal;
  machine("g1-m01");
  expect(await createNotLiveReporterV1(root,signal)()).toBeUndefined();
  expect(list()).toHaveLength(0);
  machine("g1-server");
  expect(await createNotLiveReporterV1(root,signal)()).toContain("2 reported, 0 note(s) sent");
  expect(list()).toHaveLength(2);
  writeFileSync(join(root,paths[0]!),"mine");
  await appendEventsV1(store,"g1-m21",[put(1,paths[1]!)]);
  expect(await runNotLiveTurnV1(root,async()=>"sent")).toContain("2 settled, 0 failed");
  expect(list().map(row=>row.status)).toEqual(["resolved","resolved"]);
 });
});
