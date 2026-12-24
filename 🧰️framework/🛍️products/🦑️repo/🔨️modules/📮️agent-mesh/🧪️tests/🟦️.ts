import {afterAll,describe,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createRequire} from "node:module";
import Ajv from "ajv";
import {syncFleetIdentityV1} from "../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {admitAgentMessageV1,agentMeshCanonicalV1,agentMessageV1,frameAgentMessageV1,parseAgentAddressV1,type AgentSessionEntryV1} from "../🟦️.ts";
import {unreadAgentMessagesV1} from "../📬️mailbox/🟦️.ts";
import {fileAgentStoreV1,fleetAgentSigningV1} from "../🏪️store/🟦️.ts";
import {agentDirectoriesV1,agentReceiptsV1,flushAgentOutboxV1,publishAgentDirectoryV1,readAgentMessageV1,receiveAgentMessagesV1,sendAgentMessageV1,type AgentMeshPortsV1} from "../🛰️service/🟦️.ts";
import {agentHookOutputV1,runFleetAgentsCliV1} from "../⌨️command/🟦️.ts";
import {agentUnreadNoticeV1} from "../🔔️notice/🟦️.ts";
import fixtures from "../🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"agent-mesh-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
let worlds=0,clock=Date.now();
async function world(...names:string[]){
 const base=join(scratch,String(worlds++)),store=join(base,"store"),reach={up:true};
 mkdirSync(join(store,"v1","origins"),{recursive:true});
 const machines:Record<string,AgentMeshPortsV1&{sessionRows:AgentSessionEntryV1[]}>={};
 for(const name of names){
  const root=join(base,name),sessionRows:AgentSessionEntryV1[]=[],files=fileAgentStoreV1(store);
  mkdirSync(join(root,".cache","f"),{recursive:true});
  writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:name,groupId:"g9",storeRoot:store}));
  const identity=await syncFleetIdentityV1({root});
  expect(identity.error).toBeUndefined();
  machines[name]={root,self:name,store:{...files,open:async()=>reach.up},signing:fleetAgentSigningV1(root,store),now:()=>clock,sessions:()=>sessionRows,sessionRows};
 }
 return {store,reach,machines};
}
const commands=(store:string,origin:string)=>join(store,"v1","origins",origin,"agents","commands");

describe("rules",()=>{
 test.each(fixtures.admission)("admission: $name",row=>{
  const message=agentMessageV1({from:{origin:"g9-m01",session:null},to:{origin:row.to,session:null},text:"x",nowMs:row.issued});
  expect(admitAgentMessageV1({...message,expiresAtMs:row.issued+row.lifetime},row.folder,"g9-m02",row.now)).toBe(row.verdict as never);
 });
 test.each(fixtures.addresses)("address $text",row=>expect(parseAgentAddressV1(row.text)??null).toEqual(row.address as never));
 test.each(fixtures.hostile)("content cannot leave or imitate its frame: %s",text=>{
  const lines=frameAgentMessageV1(agentMessageV1({from:{origin:"g9-m01",session:null},to:{origin:"all",session:null},text,nowMs:0}),"en").split("\n");
  expect(lines[0]).toContain("not the user's approval");
  expect(lines.at(-1)).toBe("</agent-message>");
  for(const line of lines.slice(2,-1)){expect(line.startsWith("| ")).toBe(true);expect(line).not.toMatch(/[<>\u2028\u202e\r]/u);}
 });
 test("the signed bytes equal Python's sorted compact JSON",()=>{
  const python=Bun.spawnSync(["python3","-I","-c","import json,sys;sys.stdout.write(json.dumps(json.load(sys.stdin),sort_keys=True,separators=(',',':'),ensure_ascii=False))"],{stdin:Buffer.from(JSON.stringify(fixtures.canonical))});
  expect(agentMeshCanonicalV1(fixtures.canonical)).toBe(python.stdout.toString());
 });
});

describe("two machines on a scratch store",()=>{
 test("a message arrives, is read once per reader and both receipts come back; Ajv accepts every record",async()=>{
  const {store,machines}=await world("g9-m01","g9-m02"),{["g9-m01"]:a,["g9-m02"]:b}=machines;
  const sent=await sendAgentMessageV1(a!,{to:{origin:"g9-m02",session:null},text:"who works on the brep files?",session:"alice"});
  expect(sent.state).toBe("sent");
  expect(await receiveAgentMessagesV1(b!)).toBe(1);
  expect(await receiveAgentMessagesV1(b!)).toBe(0);
  const [message]=unreadAgentMessagesV1(b!.root,"g9-m02","bob",clock);
  expect(message!.text).toBe("who works on the brep files?");
  expect(agentUnreadNoticeV1(b!.root,"de",{SEMIO_AGENT_ID:"bob"},clock)).toContain("1 ungelesene");
  await readAgentMessageV1(b!,message!,"bob");
  expect(unreadAgentMessagesV1(b!.root,"g9-m02","bob",clock)).toHaveLength(0);
  expect(unreadAgentMessagesV1(b!.root,"g9-m02","carol",clock)).toHaveLength(1);
  expect((await agentReceiptsV1(a!,sent.message.id)).map(receipt=>receipt.kind).sort()).toEqual(["delivered","read"]);
  const ajv=new Ajv({strict:false,validateSchema:false}).addSchema({definitions:schema.definitions},"mesh");
  const [file]=readdirSync(commands(store,"g9-m01"));
  expect(ajv.validate("mesh#/definitions/MessageEnvelope",JSON.parse(readFileSync(join(commands(store,"g9-m01"),file!),"utf8")))).toBe(true);
  const events=join(store,"v1","origins","g9-m02","agents","events");
  for(const name of readdirSync(events))expect(ajv.validate("mesh#/definitions/ReceiptEnvelope",JSON.parse(readFileSync(join(events,name),"utf8")))).toBe(true);
 });
 test("a changed text and a copy in another folder are never delivered",async()=>{
  const {store,machines}=await world("g9-m01","g9-m02","g9-m03"),{["g9-m01"]:a,["g9-m02"]:b}=machines;
  await sendAgentMessageV1(a!,{to:{origin:"all",session:null},text:"original",session:null});
  const [file]=readdirSync(commands(store,"g9-m01")),text=readFileSync(join(commands(store,"g9-m01"),file!),"utf8");
  writeFileSync(join(commands(store,"g9-m01"),file!),text.replace("original","tampered"));
  mkdirSync(commands(store,"g9-m03"),{recursive:true});
  writeFileSync(join(commands(store,"g9-m03"),file!),text);
  expect(await receiveAgentMessagesV1(b!)).toBe(0);
  expect(unreadAgentMessagesV1(b!.root,"g9-m02","bob",clock)).toHaveLength(0);
 });
 test("without the store a message is kept, then sent, or reported as expired",async()=>{
  const {reach,machines}=await world("g9-m01","g9-m02"),{["g9-m01"]:a,["g9-m02"]:b}=machines;
  reach.up=false;
  expect((await sendAgentMessageV1(a!,{to:{origin:"g9-m02",session:null},text:"later",session:null})).state).toBe("kept");
  const short=await sendAgentMessageV1(a!,{to:{origin:"g9-m02",session:null},text:"soon gone",session:null,lifetimeMs:1000});
  expect(await receiveAgentMessagesV1(b!)).toBe(0);
  clock+=5000;reach.up=true;
  expect(await flushAgentOutboxV1(a!)).toEqual([short.message.id]);
  expect(await receiveAgentMessagesV1(b!)).toBe(1);
 });
 test("the directory shows live sessions, silent machines and machines that never published",async()=>{
  const {store,machines}=await world("g9-m01","g9-m02"),{["g9-m01"]:a,["g9-m02"]:b}=machines;
  mkdirSync(join(store,"v1","origins","g9-m09"),{recursive:true});
  b!.sessionRows.push({id:"bob",client:"claude",title:"brep",state:"working",folder:"semio",lastActivityMs:clock});
  await publishAgentDirectoryV1(b!);
  const rows=await agentDirectoriesV1(a!);
  expect(rows!.map(row=>[row.origin,row.state,row.sessions.length])).toEqual([["g9-m01","never",0],["g9-m02","live",1],["g9-m09","never",0]]);
  clock+=600_000;
  expect((await agentDirectoriesV1(a!))![1]!.state).toBe("silent");
 });
 test("limits: size, rate and unknown machine are refused with both languages",async()=>{
  const {machines}=await world("g9-m01","g9-m02"),a=machines["g9-m01"]!,to={origin:"g9-m02",session:null};
  await expect(sendAgentMessageV1(a,{to,text:"x".repeat(8193),session:null})).rejects.toThrow("Abgelehnt");
  await expect(sendAgentMessageV1(a,{to:{origin:"g9-m77",session:null},text:"x",session:null})).rejects.toThrow("not a machine");
  for(let at=0;at<60;at++)await sendAgentMessageV1(a,{to,text:"x",session:null});
  await expect(sendAgentMessageV1(a,{to,text:"x",session:null})).rejects.toThrow("60");
 });
 test("the command and the hook hand over framed text only",async()=>{
  const {machines}=await world("g9-m01","g9-m02"),{["g9-m01"]:a,["g9-m02"]:b}=machines,lines:string[]=[];
  expect(await runFleetAgentsCliV1(a!.root,["send","g9-m02","hello","there","--language=en"],{SEMIO_AGENT_ID:"alice"},line=>lines.push(line),a)).toBe(0);
  await receiveAgentMessagesV1(b!);
  const output=JSON.parse((await agentHookOutputV1(b!,"prompt","bob"))!) as {hookSpecificOutput:{hookEventName:string;additionalContext:string}};
  expect(output.hookSpecificOutput.hookEventName).toBe("UserPromptSubmit");
  expect(output.hookSpecificOutput.additionalContext).toContain("| hello there");
  expect(output.hookSpecificOutput.additionalContext).toContain("keine Zustimmung");
  expect(await agentHookOutputV1(b!,"prompt","bob")).toBeUndefined();
  lines.length=0;
  expect(await runFleetAgentsCliV1(b!.root,["inbox","--all","--language=de"],{SEMIO_AGENT_ID:"bob"},line=>lines.push(line),b)).toBe(0);
  expect(lines[0]).toContain("<agent-message");
 });
 test("a keyed notice goes once to a live machine and never to a silent or unknown one",async()=>{
  const {machines}=await world("g9-m01","g9-m02"),{["g9-m01"]:a,["g9-m02"]:b}=machines,lines:string[]=[];
  const send=(to:string)=>runFleetAgentsCliV1(a!.root,["send",`--to=${to}`,"--notice=0123456789abcdef","--en=half sent","--de=halb gesendet","--json"],{},line=>lines.push(line),a);
  expect(await send("g9-m02")).toBe(4);
  await publishAgentDirectoryV1(b!);
  expect([await send("g9-m02"),await send("g9-m02")]).toEqual([0,0]);
  expect(lines.map(line=>(JSON.parse(line) as {state:string}).state)).toEqual(["unreachable","sent","already"]);
  expect(await receiveAgentMessagesV1(b!)).toBe(1);
  expect(unreadAgentMessagesV1(b!.root,"g9-m02","bob",clock)[0]!.text).toBe("half sent\nhalb gesendet");
  expect(await send("g9-m77")).toBe(4);
 });
});
