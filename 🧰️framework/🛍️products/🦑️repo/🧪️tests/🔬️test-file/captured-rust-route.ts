import {runTestFileCliV1} from "../../🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🟦️.ts";
export async function runCapturedBuildSourceV1(_args:readonly string[],proof:{recheck:()=>void}){
 proof.recheck();
 const file="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests/🗂️registered-surfaces/🦀️.rs",output:string[]=[];
 const code=await runTestFileCliV1(process.cwd(),["--dry-run","--json","--",file],process.env,line=>output.push(line));
 const plan=JSON.parse(output.join("\n")),route=plan.files?.[0];
 if(code!==0||plan.files.length!==1||route.file!==file||route.mode!=="cargo"||route.selection?.crate!=="semio-hub-stdio-bim"||route.selection?.target!=="registered_surfaces")throw Error("Captured registered Rust route mismatch: "+JSON.stringify({code,plan}));
 console.log("captured-registered-rust-route-ready");
}
