/** 🔏️ Contract: a graph service started for a sealed client carries the retained partition digest and store root so the launcher can acquire a new pin; an unsealed client starts the current code.
 * @see ../../🏗️composition/🌐️host/🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{join,resolve}from"node:path";
import{spawnSync}from"node:child_process";
import{HOST_SEAL_ENVIRONMENT_V1,hostSealOfEnvironmentV1,spawnHostServiceV1}from"../../🏗️composition/🌐️host/🟨️.mjs";
import{launchAgentLabelV1}from"../../🏗️composition/🌐️host/🍎️launchd/🟨️.mjs";
import cases from"./📋️.json"with{type:"json"};

const base=mkdtempSync(join(process.platform==="win32"?process.env.TEMP??"C:\\Temp":"/tmp","hs-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const digest="c".repeat(64);

test("only a client with a pin and a well-formed partition digest names a seal",()=>{
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_DIGEST:digest})).toBe(digest);
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_DIGEST:digest})).toBeUndefined();
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_DIGEST:"nothex"})).toBeUndefined();
 expect(hostSealOfEnvironmentV1({})).toBeUndefined();
});

test("the neutral seal admission cases agree with Python's regular expression reader",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,re,sys; print(json.dumps([bool(x['pin']) and bool(re.fullmatch('[a-f0-9]{64}',x['digest'])) for x in json.load(sys.stdin)]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.accepted));
 expect(cases.map(row=>!!hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:row.pin,SEMIO_SEALED_PARTITION_DIGEST:row.digest}))).toEqual(cases.map(row=>row.accepted));
});

test("launchd receives the exact seal under a distinct label and no client pin",()=>{
 const home="/Users/worker",cwd=home+"/Documents/semio",directory=join(base,"launchd"),runtime={directory,log:join(directory,"host.log"),exits:directory,tag:"123456789abc"};let loaded=false,plist="",label="";
 const run=(_:string,args:string[])=>{if(args[0]==="list")return{status:0,stdout:""};if(args[0]==="bootstrap"){loaded=true;return{status:0,stdout:""};}if(args[0]==="kickstart")return{status:0,stdout:""};if(args[0]==="print")return{status:loaded?0:1,stdout:loaded?"pid = 123\nruns = 1":""};return{status:0,stdout:""};};
 spawnHostServiceV1({command:[process.execPath,"door","repo","service","host","run"],environment:{HOME:home,SEMIO_SEALED_PARTITION_PIN:"client-pin",SEMIO_SEALED_PARTITION_ROOT:cwd,SEMIO_SEALED_PARTITION_DIGEST:digest},cwd,launchd:{route:{platform:"darwin",home,uid:501,executable:process.execPath,exists:()=>true},ensure:()=>({state:"ready"}),run,options:{write:(path:string,text:string)=>{plist=text;label=path.split("/").at(-1)!.replace(/\.plist$/u,"");},files:()=>[],wait:()=>undefined},guard:{}}})({runtime});
 expect(label).toBe(launchAgentLabelV1(directory,runtime.tag+":"+digest));expect(label).not.toBe(launchAgentLabelV1(directory,runtime.tag));
 const oracle=spawnSync("python3",["-I","-c","import json,plistlib,sys; print(json.dumps(plistlib.loads(sys.stdin.buffer.read())['EnvironmentVariables']))"],{input:plist,encoding:"utf8"});
 expect(oracle.status).toBe(0);const environment=JSON.parse(oracle.stdout);expect(environment.SEMIO_HOST_SEAL).toBe(digest);expect(environment.SEMIO_HOST_SEAL_ROOT).toBe(cwd);expect(environment.SEMIO_SEALED_PARTITION_PIN).toBeUndefined();
});

const started=async(name:string,environment:Record<string,string>)=>{
 const directory=join(base,name),runtime={directory,log:join(directory,"host.log"),exits:directory,tag:"0123456789ab"},handle=spawnHostServiceV1({command:[process.execPath,"-e","for(const n of['SEMIO_HOST_SEAL','SEMIO_HOST_SEAL_ROOT','SEMIO_SEALED_PARTITION_PIN','SEMIO_SEALED_PARTITION_ROOT','SEMIO_SEALED_PARTITION_DIGEST','SEMIO_SEALED_DOOR_DIGEST'])console.log(n+'='+(process.env[n]??'-'))"],environment:{...process.env,SEMIO_SERVICE_LAUNCHD:"off",SEMIO_SERVICE_ROUTE_REQUIRED:"",...environment},cwd:base})({runtime}) as{pid:number;alive:()=>boolean};
 for(let wait=0;wait<100&&handle.alive();wait++)await new Promise(resolve=>setTimeout(resolve,50));
 return Object.fromEntries(readFileSync(runtime.log,"utf8").split("\n").filter(line=>/^SEMIO_[A-Z_]+=/u.test(line)).map(line=>line.split("=") as[string,string]));
};

test("a sealed client forwards the digest and store root while the host acquires its own pin",async()=>{
 const seen=await started("sealed",{SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_ROOT:resolve(base,"retained"),SEMIO_SEALED_PARTITION_DIGEST:digest,SEMIO_SEALED_DOOR_DIGEST:"d".repeat(64)});
 expect(seen[HOST_SEAL_ENVIRONMENT_V1]).toBe(digest);expect(seen.SEMIO_HOST_SEAL_ROOT).toBe(resolve(base,"retained"));
 for(const name of["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST"])expect(seen[name],name).toBe("-");
},30000);

test("a service for a client without a pin carries no seal",async()=>{
 const seen=await started("live",{SEMIO_SEALED_PARTITION_PIN:"",SEMIO_SEALED_PARTITION_DIGEST:"",SEMIO_HOST_SEAL:digest,SEMIO_HOST_SEAL_ROOT:base});
 expect(seen[HOST_SEAL_ENVIRONMENT_V1]).toBe("-");expect(seen.SEMIO_HOST_SEAL_ROOT).toBe("-");
},30000);
