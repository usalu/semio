import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {fileURLToPath,pathToFileURL} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withOwnedCommandChannelV1,readOwnedCommandChannelLineV1,writeOwnedCommandChannelV1,finishOwnedCommandChannelInputV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readHeldExecFrameV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

test("held exec channel frames agree with an independent schema validator",()=>{const ajv=new Ajv();for(const row of cases){expect(validateJsonSchemaSubset(schema.$defs.Frame,row.frame).length===0).toBe(row.valid);expect(ajv.validate(schema.$defs.Frame,row.frame)).toBe(row.valid);}});

test("a valid frame cannot change its parent, nonce, digest or physical identity",()=>{const frame=cases[0]!.frame,expected={parent:frame.parent,nonce:frame.nonce,runtimeDigest:frame.runtimeDigest,device:frame.device,inode:frame.inode},db=new Database(":memory:");try{for(const changed of [{},{parent:13},{nonce:"c".repeat(32)},{runtimeDigest:"d".repeat(64)},{device:"3"},{inode:"4"}]){const value={...frame,...changed},oracle=db.query("select ?1=?6 and ?2=?7 and ?3=?8 and ?4=?9 and ?5=?10 as valid").get(value.parent,value.nonce,value.runtimeDigest,value.device,value.inode,expected.parent,expected.nonce,expected.runtimeDigest,expected.device,expected.inode) as {valid:number};let accepted=true;try{readHeldExecFrameV1(value,expected);}catch{accepted=false;}expect(accepted).toBe(Boolean(oracle.valid));}}finally{db.close();}});

test("the actual parent pipe refuses EOF before the frame and cancels after it",async()=>{
 const entry=pathToFileURL(fileURLToPath(new URL("../🟦️.ts",import.meta.url))).href,source=`const {withHeldExecFrameChannelV1}=await import(${JSON.stringify(entry)});try{await withHeldExecFrameChannelV1(async(_frame,_nonce,signal)=>{console.log("entered");if(!signal.aborted)await new Promise(done=>signal.addEventListener("abort",done,{once:true}));console.log("closed-after")});}catch{console.log("closed-before")}`;
 for(const after of [false,true])await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:exec-frame",maximumElapsedMilliseconds:10000},{test:"exec-frame"},Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"test:exec-frame-child",10000),result=await withOwnedCommandChannelV1(process.execPath,["-e",source],process.cwd(),{control,output:{maximumBytes:4096,maximumLines:32}},async channel=>{const hello=JSON.parse((await readOwnedCommandChannelLineV1(channel))!) as {nonce:string};if(after){const frame={...cases[0]!.frame,parent:process.pid,nonce:hello.nonce};await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});expect(await readOwnedCommandChannelLineV1(channel)).toBe("entered");}await finishOwnedCommandChannelInputV1(channel);return await readOwnedCommandChannelLineV1(channel);});expect(result.capture.status).toBe(0);expect(result.value).toBe(after?"closed-after":"closed-before");});
},15000);
