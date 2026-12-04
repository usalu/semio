import {appendFileSync,readFileSync,writeFileSync} from "node:fs";
import {relative} from "node:path";

const root=process.env.SEMIO_WORKSPACE_ROOT!,name=process.env.SEMIO_TASK_PROJECT!,target=process.env.SEMIO_TASK_TARGET!,trace=process.env.SEMIO_NATIVE_TASK_PROOF_TRACE!;
const args=process.argv.slice(2);
const owner=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION!);
if(owner.capabilities.tool!=="semio"||owner.capabilities.workspaceRoot!==root||!Number.isSafeInteger(owner.deadlineEpochMilliseconds)||owner.deadlineEpochMilliseconds<=Date.now()){
 throw Error("Actual original Semio task grant required: "+JSON.stringify({tool:owner.capabilities.tool??null,workspaceMatches:owner.capabilities.workspaceRoot===root,environmentRoot:root??null,issuedRoot:owner.capabilities.workspaceRoot??null,fixtureRoot:process.env.SEMIO_PRIVATE_REPOSITORY??null,hasDeadline:Number.isSafeInteger(owner.deadlineEpochMilliseconds),unexpired:owner.deadlineEpochMilliseconds>Date.now()}));
}
appendFileSync(trace,JSON.stringify({name,target,args,cwd:relative(root,process.cwd()).replaceAll("\\","/"),taskEnv:process.env.SEMIO_NATIVE_TASK_PROBE})+"\n");
process.stdout.write(`body stdout ${name}:${target}\n`);
process.stderr.write(`body stderr ${name}:${target}\n`);
if(args[0]==="cache-input")writeFileSync("leaf-result.txt",readFileSync("observed.txt"));
if(args[0]==="fail")process.exitCode=37;
if(args[0]==="cancel"){
 const delayed=`import {writeFileSync} from "node:fs";setTimeout(()=>writeFileSync(${JSON.stringify(trace+".late")},"escaped task"),1600);`;
 Bun.spawn([process.execPath,"-e",delayed],{stdout:"ignore",stderr:"ignore",stdin:"ignore"});
 process.stdout.write("body ready for cancellation\n");
 await new Promise(resolve=>setTimeout(resolve,30000));
}
