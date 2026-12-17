import {runWasmBuildCommandV1} from "../../../🟦️.ts";
import type {WasmWebBuildRequestV1} from "../../../🔌️provider/🟦️.ts";

let lines:readonly string[]=[],attempts=0;
export const configure=(value:readonly string[])=>{lines=value;attempts=0;};
export const attemptCount=()=>attempts;
export const provider={async buildWeb(request:WasmWebBuildRequestV1){
 if(++attempts>1)return;
 const control=request.control;
 await runWasmBuildCommandV1(process.execPath,["-e",`process.stderr.write(${JSON.stringify(lines.join("\n")+"\n")});process.exitCode=1;`],{cwd:process.cwd(),environment:process.env,label:"wasm-provider-tempfail",signal:control.signal,control});
}};
