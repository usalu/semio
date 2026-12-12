/** 🧪️ Plays the supervisor-level graceful restart channel end to end: a real boot stage (a copy of `../🟦️.ts` as `.cache/f/boot/stage.ts`) supervises a simulated latched daemon (it is ready and then does nothing, like a daemon whose store guard is latched; the deaf variant blocks its event loop and ignores SIGTERM), reads `supervisor-restart.json` from the origin folder of a store, stops the daemon, exits with 75, publishes a bilingual outcome and never records a watchdog kill.
 * @see ../🧬️schema/🔣️.json `SupervisorDirective`
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {bootModuleRelativeV1,directedMessageV1,directiveVerdictV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`supervisor-directed-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ajv=new Ajv({strict:false,allowUnionTypes:true}),outcomeCheck=ajv.compile({$ref:"#/definitions/DirectedOutcome",definitions:schema.definitions}),directiveCheck=ajv.compile({$ref:"#/definitions/SupervisorDirective",definitions:schema.definitions});
const wait=async(until:()=>boolean,milliseconds:number,what:string):Promise<void>=>{const end=Date.now()+milliseconds;while(!until()){if(Date.now()>end)throw Error(`timed out: ${what}`);await Bun.sleep(50);}};
const json=(file:string):Record<string,unknown>=>JSON.parse(readFileSync(file,"utf8")) as Record<string,unknown>;

const daemon=`export async function runReplicaCommandV1(args,context){
 context.write('{"version":1,"event":"started"}');
 if(context.environment.FAKE_DAEMON==="deaf")Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0);
 await new Promise(done=>{context.signal.addEventListener("abort",()=>done(),{once:true});});
 return {exitCode:0};
}
`;
function world(label:string){
 const root=temp(label),store=temp(`${label}-store`),module=join(root,...bootModuleRelativeV1.split("/")),boot=join(root,".cache","f","boot"),origin=join(store,"v1","origins","g1-test");
 for(const [path,source] of [[["🔁️replica","⌨️command","🟦️.ts"],daemon],[["🛡️resilience","🟦️.ts"],"export const selfCheckV1=async()=>({ok:true,error:null});export const startRejectionV1=async()=>null;\n"],[["🩺️attest","🟦️.ts"],"export const codeDigestV1=async()=>\"fake\";\n"]] as [string[],string][]){mkdirSync(join(module,...path.slice(0,-1)),{recursive:true});writeFileSync(join(module,...path),source);}
 mkdirSync(boot,{recursive:true});mkdirSync(origin,{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-test",groupId:"g1",storeRoot:store}));
 copyFileSync(join(import.meta.dir,"..","🟦️.ts"),join(boot,"stage.ts"));
 const directive=(sequence:number,extra:Record<string,unknown>={})=>{const value={version:1,originId:"g1-test",by:"g1-server",sequence,wallMs:Date.now(),reason:"store guard latched",...extra};expect(directiveCheck(value)||extra.originId!==undefined,JSON.stringify(directiveCheck.errors?.[0])).toBe(true);writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify(value));};
 const start=(mode:string)=>{
  const child=spawn(process.execPath,[join(boot,"stage.ts"),"run"],{env:{...process.env,SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_DIRECTIVE_MS:"100",SEMIO_FLEET_BOOT_GRACE_MS:"2500",SEMIO_FLEET_BOOT_BEAT_MS:"100",FAKE_DAEMON:mode},stdio:["ignore","pipe","pipe"]});
  let output="";child.stdout.on("data",chunk=>{output+=String(chunk);});child.stderr.on("data",chunk=>{output+=String(chunk);});
  const exited=new Promise<number|null>(done=>{child.on("exit",code=>{done(code);});});
  return {child,exited,output:()=>output,ready:()=>wait(()=>existsSync(join(boot,"ready.json")),60_000,`ready\n${output}`)};
 };
 return {root,boot,origin,directive,start,outcome:()=>json(join(origin,"supervisor-outcome.json")),local:()=>json(join(boot,"directed-restart.json"))};
}

test("the verdict on an order file is closed, origin-bound and idempotent by its sequence",()=>{
 const good={version:1 as const,originId:"a",by:"b",sequence:3,wallMs:1,reason:"x"};
 expect(directiveVerdictV1(undefined,"a",0)).toEqual({kind:"idle"});
 expect(directiveVerdictV1(good,"a",0)).toEqual({kind:"due",directive:good});
 expect(directiveVerdictV1(good,"a",3)).toEqual({kind:"idle"});
 expect(directiveVerdictV1(good,"a",4)).toEqual({kind:"idle"});
 expect(directiveVerdictV1(good,"z",0)).toEqual({kind:"refused",why:"origin"});
 for(const bad of [null,[],"x",{...good,extra:1},{...good,version:2},{...good,sequence:0},{...good,sequence:1.5},{...good,by:"a b"},{...good,reason:"x".repeat(501)},{...good,drainMs:10}])expect(directiveVerdictV1(bad,"a",0),JSON.stringify(bad)).toEqual({kind:"refused",why:"shape"});
 expect(directiveVerdictV1({...good,drainMs:5000},"a",0).kind).toBe("due");
 const messages=schema.definitions.Messages.const as Record<string,{en:string;de:string}>;
 expect(directedMessageV1("stopping",3,"b")).toEqual({en:messages.stopping!.en.replace("{sequence}","3").replace("{by}","b"),de:messages.stopping!.de.replace("{sequence}","3").replace("{by}","b")});
 expect(directedMessageV1("restarted",3,"b")).toEqual({en:messages.restarted!.en.replace("{sequence}","3").replace("{by}","b"),de:messages.restarted!.de.replace("{sequence}","3").replace("{by}","b")});
});

test("a latched daemon is stopped gracefully on the order, the stage exits 75 without any watchdog record, runs a sequence once and answers in two languages",async()=>{
 const w=world("latched");
 const first=w.start("latched");
 await first.ready();
 w.directive(1,{drainMs:5000});
 expect(await first.exited,first.output()).toBe(75);
 expect(w.local()).toMatchObject({state:"stopping",sequence:1,classification:"directed-restart",forced:false,exitCode:0});
 expect(w.outcome()).toEqual(w.local());
 expect(outcomeCheck(w.outcome()),JSON.stringify(outcomeCheck.errors?.[0])).toBe(true);
 expect((w.outcome().message as {en:string;de:string}).de.length).toBeGreaterThan(10);
 expect(existsSync(join(w.boot,"loop-blocked-restart.json"))).toBe(false);
 expect(existsSync(join(w.root,".cache","f","code","history.json"))).toBe(false);
 expect(json(join(w.boot,"directed-handled.json"))).toEqual({version:1,sequence:1});
 const second=w.start("latched");
 await second.ready();
 await wait(()=>(w.outcome() as {state:string}).state==="restarted",30_000,"restarted outcome");
 expect(w.outcome()).toMatchObject({state:"restarted",sequence:1,classification:"directed-restart"});
 await Bun.sleep(1500);
 expect(second.child.exitCode,"the handled sequence 1 must not stop the daemon again").toBeNull();
 w.directive(2);
 expect(await second.exited,second.output()).toBe(75);
 expect(w.outcome()).toMatchObject({state:"stopping",sequence:2});
},180_000);

test("a deaf daemon that blocks its event loop is killed after the drain bound and still classified as a directed restart",async()=>{
 const w=world("deaf");
 const run=w.start("deaf");
 await run.ready();
 const at=Date.now();
 w.directive(7,{drainMs:1500});
 expect(await run.exited,run.output()).toBe(75);
 expect(Date.now()-at).toBeLessThan(20_000);
 expect(w.outcome()).toMatchObject({state:"stopping",sequence:7,forced:true,classification:"directed-restart"});
 expect(existsSync(join(w.boot,"loop-blocked-restart.json"))).toBe(false);
 expect(existsSync(join(w.root,".cache","f","code","history.json"))).toBe(false);
},120_000);

test("an order for another origin or a malformed file is refused with an outcome and never stops the daemon",async()=>{
 const w=world("refused");
 const run=w.start("latched");
 await run.ready();
 w.directive(1,{originId:"g1-other"});
 await wait(()=>existsSync(join(w.origin,"supervisor-outcome.json")),30_000,"refused outcome");
 expect(w.outcome()).toMatchObject({state:"refused",classification:"refused-directive",reason:"origin"});
 expect(outcomeCheck(w.outcome()),JSON.stringify(outcomeCheck.errors?.[0])).toBe(true);
 writeFileSync(join(w.origin,"supervisor-restart.json"),"{not json");
 await wait(()=>(w.outcome() as {reason:string}).reason==="shape",30_000,"shape outcome");
 await Bun.sleep(800);
 expect(run.child.exitCode).toBeNull();
 expect(existsSync(join(w.boot,"directed-handled.json"))).toBe(false);
 run.child.kill("SIGTERM");
 await run.exited;
},120_000);
