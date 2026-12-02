import{test,expect}from"bun:test";
import{readCargoCompilationGraphV1}from"../../🟦️.ts";

/** 🈳️ Cargo emits `{"version":1,"units":[],"roots":[]}` for a check of a crate whose targets are only tests; the refusal names the selection and the flag that fixes it instead of an internal error. */
test("an empty unit graph is refused with the cause of the empty selection",()=>{
 expect(()=>readCargoCompilationGraphV1({version:1,units:[],roots:[]},{packages:[],workspace_root:"/w"},"/w")).toThrow("no compilation units");
 expect(()=>readCargoCompilationGraphV1({version:2,units:[],roots:[]},{packages:[]},"/w")).toThrow("Complete original Cargo unit graph required");
});
