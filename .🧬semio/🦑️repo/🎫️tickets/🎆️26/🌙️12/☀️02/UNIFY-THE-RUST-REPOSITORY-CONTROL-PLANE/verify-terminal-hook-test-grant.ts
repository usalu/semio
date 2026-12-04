import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [repo,directory,...args]=process.argv.slice(2);
const root=process.cwd();
if(!repo||!directory||args.length!==2||args[0]!=="run"||!/^workspace:setup-devcontainer-(start|attach)$/u.test(args[1]??""))throw Error("Exact terminal hook fixture required");
const scratch=resolve(directory);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {withBuildCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1}=await import(pathToFileURL(resolve(root,library,"🏗️build/🌡️host-capacity/🟦️.ts")).href);
const environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:scratch};
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:4,totalMegabytes:8192,availableMegabytes:5800,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:20,openFilesMaximum:4000,attachedImages:0},swappedOutMegabytes:0});
await withBuildCapacityV1(args,environment,async({handle})=>{
 if(!handle||handle.inherited||handle.bypassed||handle.reservedMegabytes!==BUILD_HOST_CAPACITY_POLICY_V1.kinds.script.megabytes)throw Error("Exact fixture grant required");
 console.error("SEMIO_TEST_TERMINAL_HOOK_GRANT "+handle.reservedMegabytes);
 const child=Bun.spawn([repo,"--lang=en",...args],{cwd:root,env:{...environment,...handle.environment},stdio:["ignore","inherit","inherit"]});
 process.exitCode=await child.exited;
},{repositoryRoot:root,directory:scratch,policy:BUILD_HOST_CAPACITY_POLICY_V1,sample,observe:async()=>160,disk:{partition:()=>undefined}});
