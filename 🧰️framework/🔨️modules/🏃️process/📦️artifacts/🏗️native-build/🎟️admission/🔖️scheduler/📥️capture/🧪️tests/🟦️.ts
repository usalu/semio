import Ajv from "ajv";
import {Database} from "bun:sqlite";
import policy from "../🧬️schema/🔣️.json" with {type:"json"};
import {expect, test} from "bun:test";
import {createInterface} from "node:readline";
import {Readable} from "node:stream";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import receipt from "../../🧬️schema/🔣️.json" with {type:"json"};
import {captureSchedulerOutputV1} from "../🟦️.ts";

function byteStream(value:string):Readable {
 const bytes=Buffer.from(value);
 return Readable.from((function*(){for(let i=0;i<bytes.length;i+=3)yield bytes.subarray(i,i+3);})());
}

test("scheduler output retains real executable frames and drains both diagnostic streams",async()=>{
 const stdout=fixture.artifacts.map(row=>JSON.stringify(row)).concat(fixture.stdout).join("\r\n");
 const independent=new Map<string,string>();
 for await(const line of createInterface({input:byteStream(stdout),crlfDelay:Infinity})){
  if(!line.startsWith("{"))continue;
  const row=JSON.parse(line);
  if(row.reason==="compiler-artifact"&&typeof row.executable==="string")independent.set(row.target.name,row.executable);
 }
 const captured=await captureSchedulerOutputV1(byteStream(stdout),byteStream(fixture.stderr));
 expect([...captured.executables]).toEqual(fixture.executables);
 expect(captured.executables).toEqual(independent);
 expect(captured.diagnostics).toContain(fixture.stdout);
 expect(captured.diagnostics).toContain(fixture.stderr);
 expect(captured.executableLimitExceeded).toBe(false);
});

test("scheduler output stops retaining distinct executables at the receipt bound",async()=>{
 const limit=receipt.definitions.Receipt.properties.executables.maxItems;
 const rows=Array.from({length:limit+3},(_,index)=>JSON.stringify({reason:"compiler-artifact",target:{name:`tool-${index}`},executable:`/owned/tool-${index}`}));
 const captured=await captureSchedulerOutputV1(Readable.from([Buffer.from(rows.join("\n"))]),Readable.from([]));
 expect(captured.executables.size).toBe(limit);
 expect(captured.executables.has(`tool-${limit}`)).toBe(false);
 expect(captured.executableLimitExceeded).toBe(true);
});

test("bounded receipts reject unsafe and conflicting executable frames",async()=>{
 const cases=[{name:"empty",key:"",path:"/x",accepted:false},{name:"long name",key:"n".repeat(129),path:"/x",accepted:false},{name:"long path",key:"x",path:"/"+"p".repeat(1024),accepted:false},{name:"normal",key:"scheduler",path:"/x",accepted:true}];
 const validate=new Ajv().compile({type:"object",properties:{name:receipt.definitions.Receipt.properties.executables.items.properties.name,path:receipt.definitions.Receipt.properties.executables.items.properties.path},required:["name","path"],additionalProperties:false}), db=new Database(":memory:");
 try{for(const row of cases){const accepted=Boolean((db.query("select length(?1) between 1 and 128 and length(?2) between 1 and 1024 ok").get(row.key,row.path) as {ok:number}).ok);expect(accepted,row.name).toBe(row.accepted);expect(validate({name:row.key,path:row.path}),row.name).toBe(accepted);const result=await captureSchedulerOutputV1(byteStream(JSON.stringify({reason:"compiler-artifact",target:{name:row.key},executable:row.path})),byteStream(""));expect(!result.executableLimitExceeded,row.name).toBe(accepted);}}finally{db.close();}
 const duplicate=["/x","/y"].map(executable=>JSON.stringify({reason:"compiler-artifact",target:{name:"same"},executable})).join("\n");await expect(captureSchedulerOutputV1(byteStream(duplicate),byteStream(""))).rejects.toThrow();
 expect(policy.definitions.Policy.const.maximumDiagnosticBytes).toBeGreaterThan(0);
});

test("capture bounds diagnostics and refuses oversize or broken streams",async()=>{
 const limits=policy.definitions.Policy.const;
 const lines=Array.from({length:limits.maximumDiagnosticLines+2},(_,i)=>`line-${i}`).join("\n");
 const result=await captureSchedulerOutputV1(byteStream(""),byteStream(lines));
 expect(result.diagnostics.split("\n")).toHaveLength(limits.maximumDiagnosticLines);expect(Buffer.byteLength(result.diagnostics)).toBeLessThanOrEqual(limits.maximumDiagnosticBytes);
 await expect(captureSchedulerOutputV1(Readable.from([Buffer.alloc(limits.maximumLineBytes+1,65)]),byteStream(""))).rejects.toThrow();
 const broken=Readable.from((async function*(){throw Error("stream fault");})());await expect(captureSchedulerOutputV1(broken,byteStream(""))).rejects.toThrow("stream fault");
});
