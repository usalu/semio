import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️cases.json";
import {parseMcpModelRequestV1} from "./🟦️.ts";

test("closed portable component model request",()=>{
  const db=new Database(":memory:");
  try {
    const request=parseMcpModelRequestV1(cases.valid);
    expect(request.target).toBe((db.query("select ?1 || ':component-model:' || ?2 as target").get(request.packageName,request.mode) as {target:string}).target);
    expect(Object.isFrozen(request)).toBe(true);
    for (const change of cases.invalid) expect(()=>parseMcpModelRequestV1({...cases.valid,...change})).toThrow();
  } finally {db.close();}
});

test("bounded receiver frame agrees with independent schema validator",async()=>{
 const {default:Ajv}=await import("ajv"),{default:frameSchema}=await import("./🧬️receiver.json"),{default:requestSchema}=await import("./🧬️schema.json"),{default:rows}=await import("./🧪️receiver.json"),{parseMcpModelReceiverFrameV1}=await import("./🟦️.ts"),ajv=new Ajv({strict:false});
 for(const row of rows){const oracle=Boolean(ajv.validate(frameSchema,row.frame)&&ajv.validate(requestSchema,row.frame.request));expect(oracle,row.name).toBe(row.valid);if(row.valid)expect<unknown>(parseMcpModelReceiverFrameV1(JSON.stringify(row.frame))).toEqual(row.frame);else expect(()=>parseMcpModelReceiverFrameV1(JSON.stringify(row.frame))).toThrow();}
 expect(()=>parseMcpModelReceiverFrameV1("x".repeat(4097))).toThrow();expect(()=>parseMcpModelReceiverFrameV1("{")).toThrow();
});

test("receiver refuses an invented parent before physical access",async()=>{
 const {receiveHeldMcpModelV1}=await import("./📥️receiver.ts"),{AsyncResource}=await import("node:async_hooks"),birth=new AsyncResource("receiver-test"),text=JSON.stringify({version:1,catalogPath:"catalog/generated",request:cases.valid});
 try{await expect(receiveHeldMcpModelV1("/foreign",text,cases.valid.sourceDigest,new AbortController().signal,cases.valid.sourceDigest,{} as never,birth)).rejects.toThrow();}finally{birth.emitDestroy();}
});

test("receiver rejects a mismatched runtime digest under an issued MCP parent",async()=>{
 const {receiveHeldMcpModelV1}=await import("./📥️receiver.ts"),{AsyncResource}=await import("node:async_hooks"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),birth=new AsyncResource("receiver-test"),args=["repo","dev","mcp","stdio","os"],caps={tool:"nx",buildMode:cases.valid.mode,workspaceRoot:"/fixture/live",codeRoot:"/fixture/live",arguments:args,selection:args,launches:[args],native:{artifactDirectory:"/fixture/live",transport:{maximumBytes:1,maximumLines:1},child:{maximumElapsedMilliseconds:1},network:{offline:true}}},envelope=createScriptProcessEnvelope({version:1,owner:"receiver-test",maximumElapsedMilliseconds:0},caps,Date.now());
 try{await withScriptProcessEnvelope(envelope,async parent=>{await expect(receiveHeldMcpModelV1("/foreign",JSON.stringify({version:1,catalogPath:"catalog/generated",request:cases.valid}),"0".repeat(64),new AbortController().signal,cases.valid.sourceDigest,parent,birth)).rejects.toThrow("Exact original MCP model authority required");await expect(receiveHeldMcpModelV1("/foreign",JSON.stringify({version:1,catalogPath:"catalog/generated",request:cases.valid}),cases.valid.sourceDigest,new AbortController().signal,cases.valid.sourceDigest,parent,birth)).rejects.not.toThrow("Exact original MCP model authority required");});}finally{birth.emitDestroy();}
});
