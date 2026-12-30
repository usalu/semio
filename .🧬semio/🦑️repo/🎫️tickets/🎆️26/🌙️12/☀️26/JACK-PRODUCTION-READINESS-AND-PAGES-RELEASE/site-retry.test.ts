import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./site-retry.cases.json";
import schema from "./site-retry.schema.json";
import {proveFailedSiteV1,resumeSiteDeliveryV1,reserveSiteRetryV1} from "./site-retry";
import {mkdtemp,readFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {cli,truncatedCommand,parseLog} from "./browser-site-observer.mjs";
import {createHash} from "node:crypto";
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
const id="20000101T000000000Z-1-aaaaaa",digest="a".repeat(64),root="/workspace",site="/workspace/site",requestPath="/workspace/request.json";
const req={version:1,siteName:"site",memoryMiB:1024,reason:"a concrete reservation reason",sourceSnapshotDigest:digest},request=Buffer.from(JSON.stringify(req));
const log='Run '+id+': output and log are kept on this machine in /tmp\nRun '+id+' ended with exit code 1: fail\n';
const base=()=>({terminal:{schema:"semio.jack.browser-site-observer-terminal/v1",cwd:root,innerArgv:cli(site,1024,digest).inner,outerArgv:["repo",...cli(site,1024,digest).outer],request:requestPath,requestSha256:sha(request),memoryMiB:1024,reason:req.reason,sourceSnapshotDigest:digest,site,launchedAt:9,observedAt:21,exitCode:1,signal:null,interrupted:false,streamError:null,starts:[id],ends:[{id,code:1}],publications:[],log:"/workspace/log",logSha256:sha(log)},request:Buffer.from(request),log,records:[{id,command:truncatedCommand(cli(site,1024,digest).outer),state:"failed",exitCode:1,startedAtMs:10,finishedAtMs:20}],root,site,expectedDigest:digest,requestPath,logPath:"/workspace/log"});
test("neutral fixture validates",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.name,()=>{
 const x=base();switch(c.mode){
 case "running":x.records[0].state="running";break;
 case "success":x.terminal.exitCode=0;break;
 case "missing":x.records=[];break;
 case "request":x.request=Buffer.from("{}");break;
 case "log":x.log+="changed";break;
 case "unpaired":x.terminal.ends=[];break;
 case "interrupted":x.terminal.interrupted=true;break;
 case "command":x.records[0].command="other";break;
 case "site":x.terminal.site="/other";break;
 case "time":x.records[0].finishedAtMs=22;break;
 }
 let passed=true;try{proveFailedSiteV1(x)}catch{passed=false}
 const db=new Database(":memory:");const row=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AS ok").get(sha(x.request),x.terminal.requestSha256,sha(x.log),x.terminal.logSha256,x.terminal.exitCode,1,x.records[0]?.state??"", "failed", x.terminal.interrupted?1:0,0) as any;db.close();
 if(["ok","running","success","request","log","interrupted"].includes(c.mode))expect(Boolean(row.ok)).toBe(c.valid);
 expect(passed).toBe(c.valid);
});
test("completed handoff is adopted, not rebuilt",async()=>{const calls:string[]=[];await resumeSiteDeliveryV1("complete",{verifyComplete:async()=>{calls.push("verify")},verifyFailed:async()=>{throw Error("unexpected")},reserveFresh:async()=>{throw Error("unexpected")},fresh:async()=>{throw Error("duplicate build")},promotionReady:async()=>{calls.push("ready")},promote:async()=>{calls.push("promote")},verifyPages:async()=>{calls.push("pages")}});expect(calls).toEqual(["verify","ready","promote","pages"])});
test("failed site must be proved before a fresh build",async()=>{const calls:string[]=[];await resumeSiteDeliveryV1("failed",{verifyComplete:async()=>{throw Error("unexpected")},verifyFailed:async()=>{calls.push("failed")},reserveFresh:async()=>{calls.push("reserve")},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{calls.push("ready")},promote:async()=>{calls.push("promote")},verifyPages:async()=>{calls.push("pages")}});expect(calls).toEqual(["failed","reserve","failed","fresh","ready","promote","pages"])});
test("partial promotion refuses before mutation",async()=>{const calls:string[]=[];await expect(resumeSiteDeliveryV1("complete",{verifyComplete:async()=>{},verifyFailed:async()=>{},reserveFresh:async()=>{},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{throw Error("partial")},promote:async()=>{calls.push("promote")},verifyPages:async()=>{}})).rejects.toThrow("partial");expect(calls).toEqual([])});

test("unproven failure never starts a fresh build",async()=>{const calls:string[]=[];await expect(resumeSiteDeliveryV1("failed",{verifyComplete:async()=>{},verifyFailed:async()=>{throw Error("unproven")},reserveFresh:async()=>{calls.push("reserve")},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{},promote:async()=>{calls.push("promote")},verifyPages:async()=>{}})).rejects.toThrow("unproven");expect(calls).toEqual([])});

test("an already reserved retry never starts a duplicate build",async()=>{const calls:string[]=[];await expect(resumeSiteDeliveryV1("failed",{verifyComplete:async()=>{},verifyFailed:async()=>{calls.push("failed")},reserveFresh:async()=>{throw Error("reserved")},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{},promote:async()=>{},verifyPages:async()=>{}})).rejects.toThrow("reserved");expect(calls).toEqual(["failed"])});

test("durable retry reservation is exclusive and preserves the first owner",async()=>{const dir=await mkdtemp(join(import.meta.dirname,"🗑️generated","site-retry-")),path=join(dir,"owner.json");try{await reserveSiteRetryV1(path,{site:"one"});const first=await readFile(path);await expect(reserveSiteRetryV1(path,{site:"two"})).rejects.toThrow();expect((await readFile(path)).equals(first)).toBe(true)}finally{await rm(dir,{recursive:true,force:true})}});

test("changed failed evidence after reservation never starts a build",async()=>{const calls:string[]=[];let n=0;await expect(resumeSiteDeliveryV1("failed",{verifyComplete:async()=>{},verifyFailed:async()=>{calls.push("failed");if(++n===2)throw Error("drift")},reserveFresh:async()=>{calls.push("reserve")},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{},promote:async()=>{},verifyPages:async()=>{}})).rejects.toThrow("drift");expect(calls).toEqual(["failed","reserve","failed"])});

test("missing opening proof blocks completed handoff promotion",async()=>{const calls:string[]=[];await expect(resumeSiteDeliveryV1("complete",{verifyComplete:async()=>{throw Error("opening proof unavailable")},verifyFailed:async()=>{},reserveFresh:async()=>{calls.push("reserve")},fresh:async()=>{calls.push("fresh")},promotionReady:async()=>{calls.push("ready")},promote:async()=>{calls.push("promote")},verifyPages:async()=>{calls.push("pages")}})).rejects.toThrow("opening proof unavailable");expect(calls).toEqual([])});

test("failed native evidence binds the current publication grammar",()=>{const x=base();x.log=x.log.replace("Run "+id+" ended","Static site 1234567890abcdef: 1 files, 5 bytes in "+site+"\nRun "+id+" ended");x.terminal.logSha256=sha(x.log);Object.assign(x.terminal,parseLog(x.log));expect(x.terminal.publications).toEqual([{site:"1234567890abcdef",files:1,bytes:5,out:site}]);expect(()=>proveFailedSiteV1(x)).not.toThrow();x.terminal.publications=[];expect(()=>proveFailedSiteV1(x)).toThrow()});
