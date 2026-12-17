import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {Writable} from "node:stream";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,createScriptProcessEnvelope,scriptInvocationEnvironment,withScriptProcessEnvelope} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {withOwnedCommandChannelV1,withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,writeOwnedCommandChannelV1,streamOwnedCommandChannelV1} from "../../🟦️.ts";
import fixture from "./resident.json" with {type:"json"};

const envelope=()=>createScriptProcessEnvelope({version:1,owner:"test:resident-channel",maximumElapsedMilliseconds:0},{test:"resident"},Date.now());
const output={maximumBytes:4096,maximumLines:32};
const sinks=(seen:{stdout:string;stderr:string})=>Object.fromEntries((["stdout","stderr"] as const).map(name=>[name,new Writable({write(chunk,_encoding,done){seen[name]+=chunk.toString();done();}})])) as {stdout:Writable;stderr:Writable};

test("resident channel carries a bounded auxiliary source and a live handshake together",async()=>{
 const text="source🙂".repeat(200000),digest=createHash("sha256").update(text).digest("hex"),seen={stdout:"",stderr:""},source='const fs=require("node:fs"),crypto=require("node:crypto");process.stdout.write("READY\\n");const bytes=fs.readFileSync(3);process.stdin.once("data",()=>{process.stdout.write(JSON.stringify({bytes:bytes.length,sha256:crypto.createHash("sha256").update(bytes).digest("hex")})+"\\n");process.exit(0)})';
 await withScriptProcessEnvelope(envelope(),async original=>{const control=createIssuedResourceControlV1(original,"resident:auxiliary",0),streams=sinks(seen),result=await withOwnedResidentCommandChannelV1(process.execPath,["-e",source],process.cwd(),{control,env:scriptInvocationEnvironment(original,process.env),output,sinks:streams,handshakeMilliseconds:5000,auxiliaryInput:{version:1,text}},async channel=>{expect(await readOwnedCommandChannelLineV1(channel)).toBe("READY");await streamOwnedCommandChannelV1(channel,streams);await writeOwnedCommandChannelV1(channel,{version:1,text:"go\n"});});expect(result.value.status).toBe(0);expect(JSON.parse(seen.stdout)).toEqual({bytes:Buffer.byteLength(text),sha256:digest});});
},15000);

test("resident auxiliary refusal terminates and joins the child",async()=>{
 let pid:number|null=null;const seen={stdout:"",stderr:""},source='require("node:fs").closeSync(3);process.stdout.write("READY\\n");setInterval(()=>{},1000)';
 await expect(withScriptProcessEnvelope(envelope(),async original=>{const control=createIssuedResourceControlV1(original,"resident:auxiliary-refused",0),streams=sinks(seen);await withOwnedResidentCommandChannelV1(process.execPath,["-e",source],process.cwd(),{control,env:scriptInvocationEnvironment(original,process.env),output,sinks:streams,handshakeMilliseconds:5000,auxiliaryInput:{version:1,text:"x".repeat(2*1024*1024)}},async channel=>{pid=channel.pid;await readOwnedCommandChannelLineV1(channel);await streamOwnedCommandChannelV1(channel,streams);});})).rejects.toThrow(/auxiliary/i);
 expect(pid).not.toBeNull();expect(()=>process.kill(pid!,0)).toThrow();
},15000);

test("ordinary channel refuses an unbounded Original",async()=>{
 await withScriptProcessEnvelope(envelope(),async original=>{const control=createIssuedResourceControlV1(original,"resident:ordinary",0);await expect(withOwnedCommandChannelV1(process.execPath,["-e","process.exit(0)"],process.cwd(),{control,output},async()=>{})).rejects.toThrow(/finite/iu);});
});

test("resident streams after handshake and outlives its handshake deadline",async()=>{
 const db=new Database(":memory:"),seen={stdout:"",stderr:""},source=`process.stdout.write(${JSON.stringify(fixture.hello+"\n")});process.stdin.once("data",()=>{setTimeout(()=>{process.stdout.write(${JSON.stringify(fixture.stdout)});process.stderr.write(${JSON.stringify(fixture.stderr)});process.exit(0)},${fixture.residentMilliseconds})})`;
 try{await withScriptProcessEnvelope(envelope(),async original=>{const control=createIssuedResourceControlV1(original,"resident:success",0),streams=sinks(seen),result=await withOwnedResidentCommandChannelV1(process.execPath,["-e",source],process.cwd(),{control,env:scriptInvocationEnvironment(original,process.env),output,sinks:streams,handshakeMilliseconds:fixture.handshakeMilliseconds},async channel=>{expect(await readOwnedCommandChannelLineV1(channel)).toBe(fixture.hello);await streamOwnedCommandChannelV1(channel,streams);await writeOwnedCommandChannelV1(channel,{version:1,text:fixture.reply});});expect(result.value).toEqual({status:0,signal:null});expect(result.capture.status).toBe(0);const oracle=db.query("select ? as stdout, ? as stderr, ? > ? as survives").get(fixture.stdout,fixture.stderr,fixture.residentMilliseconds,fixture.handshakeMilliseconds) as {stdout:string;stderr:string;survives:number};expect(oracle.survives).toBe(1);expect(seen).toEqual({stdout:oracle.stdout,stderr:oracle.stderr});});}finally{db.close();}
},10000);

test("resident handshake expires and joins its child",async()=>{
 let pid:number|null=null;await expect(withScriptProcessEnvelope(envelope(),async original=>{const control=createIssuedResourceControlV1(original,"resident:deadline",0),streams=sinks({stdout:"",stderr:""});await withOwnedResidentCommandChannelV1(process.execPath,["-e","setInterval(()=>{},1000)"],process.cwd(),{control,output,sinks:streams,handshakeMilliseconds:fixture.handshakeMilliseconds},async channel=>{pid=channel.pid;await readOwnedCommandChannelLineV1(channel);});})).rejects.toThrow(/deadline|timeout|handshake/iu);expect(pid).not.toBeNull();expect(()=>process.kill(pid!,0)).toThrow();
},10000);

test("resident cancellation stops the child after handshake",async()=>{
 const stop=new AbortController(),reason=Error("resident cancelled"),seen={stdout:"",stderr:""};let pid:number|null=null;await expect(withScriptProcessEnvelope(envelope(),async original=>{const base=createIssuedResourceControlV1(original,"resident:cancel",0),control=createRequestedIssuedResourceControlV1(base,0,stop.signal),streams=sinks(seen);await withOwnedResidentCommandChannelV1(process.execPath,["-e","process.stdout.write(\"READY\\n\");process.stdin.once(\"data\",()=>setInterval(()=>{},1000))"],process.cwd(),{control,output,sinks:streams,handshakeMilliseconds:fixture.handshakeMilliseconds},async channel=>{pid=channel.pid;expect(await readOwnedCommandChannelLineV1(channel)).toBe(fixture.hello);await streamOwnedCommandChannelV1(channel,streams);await writeOwnedCommandChannelV1(channel,{version:1,text:fixture.reply});setTimeout(()=>stop.abort(reason),50);});})).rejects.toBe(reason);expect(pid).not.toBeNull();expect(()=>process.kill(pid!,0)).toThrow();
},10000);

test("Original cancellation interrupts a blocked resident handshake and joins its child",async()=>{
 const db=new Database(":memory:"),stop=new AbortController(),reason=Error("blocked handshake cancelled"),started=performance.now();let pid:number|null=null;
 try{await expect(withScriptProcessEnvelope(envelope(),async original=>{const base=createIssuedResourceControlV1(original,"resident:blocked-cancel",0),control=createRequestedIssuedResourceControlV1(base,0,stop.signal),streams=sinks({stdout:"",stderr:""});await withOwnedResidentCommandChannelV1(process.execPath,["-e","setInterval(()=>{},1000)"],process.cwd(),{control,output,sinks:streams,handshakeMilliseconds:5000},async channel=>{pid=channel.pid;setTimeout(()=>stop.abort(reason),50);await new Promise<void>(()=>{});});})).rejects.toBe(reason);const elapsed=performance.now()-started,oracle=db.query("select ? < ? as prompt").get(elapsed,2500) as {prompt:number};expect(oracle.prompt).toBe(1);expect(pid).not.toBeNull();expect(()=>process.kill(pid!,0)).toThrow();}finally{db.close();}
},10000);

test("resident handshake timeout drains blocked buffered output",async()=>{
 const source=`process.stderr.write(${JSON.stringify(fixture.stderr)});setTimeout(()=>process.stdout.write(${JSON.stringify(fixture.hello+"\n")}),50);setInterval(()=>{},1000)`;
 const db=new Database(":memory:"),started=performance.now();let pid:number|null=null,blocked="";
 try{
  await withScriptProcessEnvelope(envelope(),async original=>{
   const control=createIssuedResourceControlV1(original,"resident:blocked-output",0);
   const streams={...sinks({stdout:"",stderr:""}),stderr:new Writable({write(chunk){blocked+=chunk.toString();}})};
   const result=withOwnedResidentCommandChannelV1(process.execPath,["-e",source],process.cwd(),{control,output,sinks:streams,handshakeMilliseconds:fixture.handshakeMilliseconds},async channel=>{
    pid=channel.pid;
    expect(await readOwnedCommandChannelLineV1(channel)).toBe(fixture.hello);
    await streamOwnedCommandChannelV1(channel,streams);
   });
   await expect(result).rejects.toThrow(/handshake deadline/iu);
   expect(control.remainingMilliseconds()).toBeNull();
  });
  const oracle=db.query("select ? as diagnostic, ? < ? as prompt").get(fixture.stderr,performance.now()-started,2500);
  expect(oracle).toEqual({diagnostic:blocked,prompt:1});
  expect(pid).not.toBeNull();expect(()=>process.kill(pid!,0)).toThrow();
 }finally{db.close();}
},10000);
