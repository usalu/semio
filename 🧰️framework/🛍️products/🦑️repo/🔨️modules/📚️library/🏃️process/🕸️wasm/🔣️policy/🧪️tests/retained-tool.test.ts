import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {join,resolve} from "node:path";
import {resolveWasmBindgenBin,type WasmBindgenToolPortV1} from "../🟦️.ts";
import fixture from "./retained-tool.json" with {type:"json"};

test("retained wasm lock and managed tool have distinct roots",()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:3}}},fixture)).toBe(true);
 const cut=resolve("fixture-cut"),workspace=resolve("fixture-workspace"),managed=join(workspace,"owned","wasm-bindgen"),db=new Database(":memory:");
 try{for(const row of fixture.cases){const calls:string[]=[],port:WasmBindgenToolPortV1={lock:root=>{calls.push("lock:"+root);return '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.129"\n';},prepared:root=>{calls.push("tool:"+root);return join(root,"owned","wasm-bindgen");},lookup:()=>null,exists:path=>path===managed,probe:()=>({status:0,stdout:"wasm-bindgen "+row.version})},environment=row.explicit?{SEMIO_TOOL_WASM_BINDGEN:join("owned","wasm-bindgen")}:{},ok=Boolean(db.query("select ? = ?").values(row.version,"0.2.129")[0]![0]);expect(ok).toBe(row.accept);
  if(ok)expect((resolveWasmBindgenBin as Function)(cut,environment,port,workspace)).toBe(managed);else expect(()=>(resolveWasmBindgenBin as Function)(cut,environment,port,workspace)).toThrow();
  expect(calls[0]).toBe("lock:"+cut);if(!row.explicit)expect(calls).toContain("tool:"+workspace);
 }}finally{db.close();}
});
