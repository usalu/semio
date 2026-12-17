/** 🔏️ Contract: a graph service started for a sealed client carries the digest of the client's partition group and never the client's pin, door or root, so its launcher runs the seal of the client; a client that does not run from a sealed pin starts the current code and carries none.
 * @see ../../🏗️composition/🌐️host/🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{HOST_SEAL_ENVIRONMENT_V1,hostSealOfEnvironmentV1,spawnHostServiceV1}from"../../🏗️composition/🌐️host/🟨️.mjs";

const base=mkdtempSync(join(process.platform==="win32"?process.env.TEMP??"C:\\Temp":"/tmp","hs-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const digest="c".repeat(64);

test("only a client with a pin and a well-formed partition digest names a seal",()=>{
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_DIGEST:digest})).toBe(digest);
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_DIGEST:digest})).toBeUndefined();
 expect(hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_DIGEST:"nothex"})).toBeUndefined();
 expect(hostSealOfEnvironmentV1({})).toBeUndefined();
});

const started=async(name:string,environment:Record<string,string>)=>{
 const directory=join(base,name),runtime={directory,log:join(directory,"host.log"),exits:directory,tag:"0123456789ab"},handle=spawnHostServiceV1({command:[process.execPath,"-e","for(const n of['SEMIO_HOST_SEAL','SEMIO_SEALED_PARTITION_PIN','SEMIO_SEALED_PARTITION_ROOT','SEMIO_SEALED_PARTITION_DIGEST','SEMIO_SEALED_DOOR_DIGEST'])console.log(n+'='+(process.env[n]??'-'))"],environment:{...process.env,SEMIO_SERVICE_LAUNCHD:"off",SEMIO_SERVICE_ROUTE_REQUIRED:"",...environment},cwd:base})({runtime}) as{pid:number;alive:()=>boolean};
 for(let wait=0;wait<100&&handle.alive();wait++)await new Promise(resolve=>setTimeout(resolve,50));
 return Object.fromEntries(readFileSync(runtime.log,"utf8").split("\n").filter(line=>/^SEMIO_[A-Z_]+=/u.test(line)).map(line=>line.split("=") as[string,string]));
};

test("a service for a sealed client runs with the seal digest only",async()=>{
 const seen=await started("sealed",{SEMIO_SEALED_PARTITION_PIN:"token",SEMIO_SEALED_PARTITION_ROOT:"/somewhere",SEMIO_SEALED_PARTITION_DIGEST:digest,SEMIO_SEALED_DOOR_DIGEST:"d".repeat(64)});
 expect(seen[HOST_SEAL_ENVIRONMENT_V1]).toBe(digest);
 for(const name of["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST"])expect(seen[name],name).toBe("-");
},30000);

test("a service for a client without a pin carries no seal",async()=>{
 const seen=await started("live",{SEMIO_SEALED_PARTITION_PIN:"",SEMIO_SEALED_PARTITION_DIGEST:""});
 expect(seen[HOST_SEAL_ENVIRONMENT_V1]).toBe("-");
},30000);
