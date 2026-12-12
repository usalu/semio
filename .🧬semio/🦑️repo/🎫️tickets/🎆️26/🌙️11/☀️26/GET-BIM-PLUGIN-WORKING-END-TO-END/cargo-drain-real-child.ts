import {CargoDiagnosticDrainV1} from "./cargo-failure-custody.ts";
import {resolve} from "node:path";
const {runDirectoryV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts"));
const drain=new CargoDiagnosticDrainV1("nested",()=>{},()=>{},id=>runDirectoryV1(process.cwd(),id));
drain.stdout(JSON.stringify({reason:"compiler-message",message:{level:"error",message:"nested error"}}));
if(drain.finish(process.env,19,null).kind!=="saved")throw Error("nested managed custody failed");
