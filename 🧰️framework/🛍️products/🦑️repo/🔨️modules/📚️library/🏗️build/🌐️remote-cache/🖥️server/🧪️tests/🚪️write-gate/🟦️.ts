import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasVolumeGateV1,casVolumeGateRefusalV1} from "../../../../🗄️cas/🧊️volume/🚪️gate/🟦️.ts";
import {createRemoteCacheRefusalLogV1} from "../../🚨️refusals/🟦️.ts";
import {startRemoteCacheServerV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const auth={authorization:"Bearer t"},bytes=new Uint8Array([1,2,3,4]),digest=createHash("sha256").update(bytes).digest("hex");
const start=async(writeGate:()=>Readonly<{retryAfterSeconds:number;text:string}>|undefined,report?:(line:string)=>void)=>{
 const base=mkdtempSync(join(tmpdir(),"rcache-gate-"));scratch.push(base);
 const server=await startRemoteCacheServerV1({directory:join(base,"cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"t"},validation:"off",startupScan:"await",writeGate,...report===undefined?{}:{report}});
 return {server,base};
};

test("while the volume is not mounted every write is a retryable 503 that names itself, reads of absent objects are misses, nothing is written, and the gate opens again by itself",async()=>{
 let mounted=false,clock=0;
 const gate=createCasVolumeGateV1({applies:()=>true,mounted:()=>mounted,now:()=>clock}),lines:string[]=[];
 const {server,base}=await start(()=>gate.open()?undefined:casVolumeGateRefusalV1("/store/cas"),line=>lines.push(line));
 try{
  const before=readdirSync(join(base,"cache")).sort();
  for(const path of [`/main/cas/${digest}`,`/main/ac/${digest}`]){
   const refused=await fetch(`${server.url}${path}`,{method:"PUT",headers:auth,body:bytes});
   expect(refused.status).toBe(503);
   expect(refused.headers.get("x-semio-refusal")).toBe("volume-healing");
   expect(Number(refused.headers.get("retry-after"))).toBeGreaterThanOrEqual(1);
   const text=await refused.text();expect(text).toContain(" / ");expect(text).toContain("/store/cas");
  }
  const leased=await fetch(`${server.url}/main/cas/${digest}`,{method:"DELETE",headers:{...auth,"x-semio-cas-lease":"x"}});
  expect(leased.status).not.toBe(200);
  const miss=await fetch(`${server.url}/main/cas/${digest}`,{headers:auth});
  expect(miss.status).toBe(404);await miss.arrayBuffer();
  expect(readdirSync(join(base,"cache")).sort(),"nothing was spilled").toEqual(before);
  mounted=true;clock=5000;
  const stored=await fetch(`${server.url}/main/cas/${digest}`,{method:"PUT",headers:auth,body:bytes});
  expect(stored.status).toBe(200);await stored.text();
  const read=await fetch(`${server.url}/main/cas/${digest}`,{headers:auth});
  expect(read.status).toBe(200);expect(new Uint8Array(await read.arrayBuffer())).toEqual(bytes);
  expect(existsSync(join(base,"cache"))).toBe(true);
 }finally{await server.stop();}
 expect(lines.some(line=>line.includes("503"))).toBe(true);
});

test("the refusal log counts and says the refused writes in both languages",()=>{
 const lines:string[]=[],log=createRemoteCacheRefusalLogV1({report:line=>lines.push(line),intervalMilliseconds:60000,now:()=>0});
 log.record("volume-healing");log.flush();
 expect(log.total("volume-healing")).toBe(1);expect(lines[0]).toContain(" / ");expect(lines[0]).toContain("volume-healing");
});
