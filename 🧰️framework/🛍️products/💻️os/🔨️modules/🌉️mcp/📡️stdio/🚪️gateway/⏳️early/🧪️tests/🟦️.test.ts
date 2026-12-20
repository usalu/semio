import {test,expect} from "bun:test";
import {join} from "node:path";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {PassThrough} from "node:stream";
import {beginEarlyMcpInputV1,prependEarlyMcpInputV1} from "../🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
test("developer entry exits quietly when stdin closes before startup", async () => {
  const child = Bun.spawn(["repo", "dev", "mcp", "stdio", "os"], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  child.stdin.end();
  const [code, stdout, stderr] = await Promise.all([
    child.exited,
    new Response(child.stdout).text(),
    new Response(child.stderr).text(),
  ]);
  expect(code).toBe(0);
  expect(stdout).toBe("");
  expect(stderr).toBe("");
}, 30_000);
const worker=join(import.meta.dir,"worker.ts"),decoder=new TextDecoder();
async function launched(mode:string,marker?:string){const child=Bun.spawn([process.execPath,worker,mode,...marker?[marker]:[]],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});const reader=child.stdout.getReader();let text="";while(!text.includes("ready\n")){const part=await reader.read();if(part.done)throw Error("child failed before ready");text+=decoder.decode(part.value)}return {child,reader,text}};
async function rest(reader:ReadableStreamDefaultReader<Uint8Array>){let text="";for(;;){const part=await reader.read();if(part.done)return text;text+=decoder.decode(part.value)}}
test("early owner replays native prelude and buffered input once, in order",async()=>{expect(new Ajv().validate({type:"object",required:["version","maximumBytes","prelude","early","late","expected"],additionalProperties:false,properties:{version:{const:1},maximumBytes:{type:"integer",minimum:1},prelude:{type:"string"},early:{type:"string"},late:{type:"string"},expected:{type:"string"}}},fixture)).toBe(true);const db=new Database(":memory:");try{expect((db.query("select ? || ? || ? as value").get(fixture.prelude,fixture.early,fixture.late) as {value:string}).value).toBe(fixture.expected)}finally{db.close()}const {child,reader}=await launched("replay");child.stdin.write(fixture.early);await Bun.sleep(300);child.stdin.write(fixture.late+"\n");child.stdin.end();expect(await child.exited).toBe(0);expect(await rest(reader)).toContain("bytes:"+fixture.expected)});
for(const mode of ["queue","provision"]){test("EOF cancels early "+mode,async()=>{const {child,reader}=await launched(mode);child.stdin.end();expect(await child.exited).toBe(0);expect(await rest(reader)).toContain("cancelled")})}
test("bounded early input cancels on overflow",async()=>{const {child,reader}=await launched("overflow");child.stdin.write("x".repeat(fixture.maximumBytes+1));expect(await child.exited).toBe(0);expect(await rest(reader)).toContain("cancelled")});

test("EOF cancels and drains the real dependency child under issued invocation",async()=>{const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket scratch required");const dir=mkdtempSync(join(scratch,"mcp-")),marker=join(dir,"started");try{const {child,reader}=await launched("provision-real",marker);for(let i=0;i<1000&&!existsSync(marker);i++)await Bun.sleep(10);expect(existsSync(marker)).toBe(true);child.stdin.end();expect(await child.exited).toBe(0);expect(await rest(reader)).toContain("cancelled")}finally{rmSync(dir,{recursive:true,force:true})}},20000);

test("EOF withdraws an actual queued root capacity request",async()=>{const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket scratch required");const dir=mkdtempSync(join(scratch,"mcpq-")),marker=join(dir,"queued");try{const {child,reader}=await launched("queue-real",dir);for(let i=0;i<1000&&!existsSync(marker);i++)await Bun.sleep(10);expect(existsSync(marker)).toBe(true);child.stdin.end();expect(await child.exited).toBe(0);expect(await rest(reader)).toContain("cancelled")}finally{rmSync(dir,{recursive:true,force:true})}},20000);

test("gateway receives the early and native prelude exactly once",async()=>{const {serveWarmMcpGateway}=await import("../../🟦️.ts"),input=new PassThrough(),output=new PassThrough(),early=beginEarlyMcpInputV1(input),frames:string[]=[];let stopped=false;output.on("data",chunk=>frames.push(String(chunk)));input.write(JSON.stringify({jsonrpc:"2.0",id:2,method:"ping"})+"\n");await new Promise<void>(resolve=>setImmediate(resolve));expect(prependEarlyMcpInputV1(input,Buffer.from(JSON.stringify({jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-03-26",capabilities:{}}})+"\n"))).toBe(true);const serving=serveWarmMcpGateway({input,output,command:()=>process.execPath,args:[],cwd:process.cwd(),env:process.env,stage:(_progress,signal)=>new Promise<number>(resolve=>signal.addEventListener("abort",()=>{stopped=true;resolve(0)},{once:true}))});for(let i=0;i<100&&frames.join("").split("\n").filter(Boolean).length<2;i++)await Bun.sleep(10);input.end();expect(await serving).toBe(0);const replies=frames.join("").split("\n").filter(Boolean).map(line=>JSON.parse(line));expect(replies.map(row=>row.id)).toEqual([1,2]);expect(stopped).toBe(true);early.dispose()});
