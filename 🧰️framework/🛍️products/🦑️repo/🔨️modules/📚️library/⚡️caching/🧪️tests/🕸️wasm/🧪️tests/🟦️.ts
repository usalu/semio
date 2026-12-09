import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolveWasmBindgenBin,type WasmBindgenToolPortV1} from "../../../../🏃️process/🕸️wasm/🔣️policy/🟦️.ts";

test("wasm-bindgen failure identifies each candidate and its outcome",()=>{
 const require=createRequire(import.meta.url),Ajv=require("ajv").default,fixture=JSON.parse(readFileSync(new URL("../../🧫️fixtures/🕸️wasm/bindgen.json",import.meta.url),"utf8")),schema=JSON.parse(readFileSync(new URL("../../🧫️fixtures/🕸️wasm/bindgen.schema.json",import.meta.url),"utf8")),owned=process.execPath,lock='[[package]]\nname = "wasm-bindgen"\nversion = "'+fixture.locked+'"\n';
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 for(const row of fixture.diagnostics){const port:WasmBindgenToolPortV1={lock:()=>lock,prepared:()=>owned,lookup:()=>null,exists:()=>row.exists,probe:()=>({status:row.status,stdout:row.output})};expect(()=>resolveWasmBindgenBin(process.cwd(),{},port),row.name).toThrow("prepared / vorbereitet: "+owned+" — "+row.expected);expect(()=>resolveWasmBindgenBin(process.cwd(),{},port),row.name).toThrow("PATH: unavailable / nicht vorhanden");}
});
