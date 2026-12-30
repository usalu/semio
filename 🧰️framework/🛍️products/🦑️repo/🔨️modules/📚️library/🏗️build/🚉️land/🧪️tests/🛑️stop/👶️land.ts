/** 👶️ A real landing process on a small tree for the stop proof: the real command, flow, overlay, Rust graph and Rust child handling; only the cargo and the other gates are fakes. With `tests` the gate runs the real test runner on `👶️hang` of this checkout; with `stage` the same runs through `repo stage test`. Usage: bun 👶️land.ts <directory> <rust|silent|tests|stage> */
import {chmodSync,existsSync,mkdirSync,symlinkSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {landCheckoutV1,readLandPolicyV1,type LandPolicyV1} from "../../🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";
import {landTestsV1} from "../../🔬️gates/🟦️.ts";
import {runStageCliV1} from "../../🎭️stage-run/⌨️command/🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1} from "../../🎭️stage-run/🟦️.ts";
import {rustSpawnV1} from "../../../🦀️rust-change/🚦️gate/🟦️.ts";
import rustPolicy from "../../../🦀️rust-change/🔣️.json" with {type:"json"};

const [directory,phase]=process.argv.slice(2) as [string,"rust"|"silent"|"tests"|"stage"],root=join(directory,"live"),stage=join(directory,"stage"),cache=join(directory,"cache");
const write=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
let checkout=import.meta.dir;while(!existsSync(join(checkout,"MODULE.bazel"))&&dirname(checkout)!==checkout)checkout=dirname(checkout);
mkdirSync(join(root,"locks"),{recursive:true});
write("tsconfig.json","{}");write("package.json","{}");write("landings.md","# landings\n");write("Cargo.toml",'[workspace]\nmembers=["🧰️framework/*"]\n');
symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
for(let index=0;index<(phase==="silent"?4000:2);index++){write(`🧰️framework/c${index}/Cargo.toml`,`[package]\nname="c${index}"\n`);write(`🧰️framework/c${index}/src/lib.rs`,"");}
write("🧰️framework/c1/🧪️tests/🟦️.ts","");
const policy=readLandPolicyV1(),limits={...policy,areas:[{prefix:"🧰️framework",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:true,roots:["🧰️framework"],rustRoots:[],rootFiles:["tsconfig.json","package.json","Cargo.toml"],links:["node_modules"],inputs:[]},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
landCheckoutV1(root,stage,["🧰️framework/c1/src/lib.rs","🧰️framework/c1/🧪️tests/🟦️.ts"],{lane:"T1",title:"stop proof"},root,limits);
writeFileSync(join(stage,"tree/🧰️framework/c1/src/lib.rs"),"pub fn changed() {}\n");
const cargo=join(import.meta.dir,"👶️cargo.sh");chmodSync(cargo,0o755);process.env[rustPolicy.gate.binaryVariable]=cargo;
const journal={excluder:()=>()=>false,cursor:async()=>({epoch:"0123456789abcdef",seq:1}),since:async()=>({exact:true as const,cursor:{epoch:"0123456789abcdef",seq:1},rows:[]})};
const green=async()=>({passed:true,lines:[] as string[]});
const hang="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/👶️hang/🟦️.ts",real:typeof landTestsV1=request=>landTestsV1({...request,overlay:checkout,machineRoot:checkout,state:join(checkout,".cache"),files:[hang]});
process.env.SEMIO_STOP_PROOF_DIRECTORY=directory;
if(phase==="stage")process.exit(await runStageCliV1(root,["test",stage,"🧰️framework/c1/🧪️tests/🟦️.ts","--language","en"],process.env,line=>console.log(line),{directory:root,notice:line=>console.error(line),run:{policy:limits,rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:200},overlayBase:join(cache,"overlay"),journal:null,tests:real}}));
process.exit(await runLandCliV1(root,["check",stage,"--language","en"],process.env,line=>console.log(line),{directory:root,policy:limits,notice:line=>console.error(line),run:{cacheDirectory:cache,journal:journal as never,running:async()=>[],healthy:async()=>{},liveGaps:async()=>[],bench:green,typecheck:green,tests:phase==="tests"?real:green,
 rust:async request=>{if(phase==="rust")await rustSpawnV1({root,overlay:request.overlay,group:{id:0,crates:["c1"],jobs:1,workspace:"Cargo.toml"},phase:"check",environment:{FAKE_PID:join(directory,"cargo.pid")},door:{kind:"overlay",root:request.overlay,cwd:request.overlay},...request.signal?{signal:request.signal}:{}} as never);return {passed:true,lines:[]};}}}));
