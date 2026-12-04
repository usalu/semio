import {appendFileSync,readFileSync,writeFileSync} from "node:fs";
import {relative} from "node:path";

const root=process.env.SEMIO_WORKSPACE_ROOT!,name=process.env.SEMIO_TASK_PROJECT!,target=process.env.SEMIO_TASK_TARGET!,trace=process.env.SEMIO_NATIVE_TASK_PROOF_TRACE!;
const args=process.argv.slice(2);
const owner=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION!);
const finite=Number.isSafeInteger(owner.deadlineEpochMilliseconds)&&owner.deadlineEpochMilliseconds>Date.now();
const unbounded=process.env.SEMIO_NATIVE_TASK_PROOF_UNBOUNDED==="1"&&owner.deadlineEpochMilliseconds===null&&owner.policy.maximumElapsedMilliseconds===0;
if(owner.capabilities.tool!=="semio"||owner.capabilities.workspaceRoot!==root||!finite&&!unbounded){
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

if(process.env.SEMIO_NATIVE_TASK_PROOF_HOLD==="1"&&name==="app"){
 const watchChanges=process.env.SEMIO_NATIVE_TASK_PROOF_WATCH_CHANGES;
 if(watchChanges)writeFileSync(watchChanges,JSON.stringify({files:JSON.parse(process.env.SEMIO_BUILD_CHANGED_FILES!),projects:JSON.parse(process.env.SEMIO_BUILD_CHANGED_PROJECTS!)}));
 const delayed=`import {writeFileSync} from "node:fs";setTimeout(()=>writeFileSync(${JSON.stringify(trace+".late")},"escaped task"),20000);`;
 const child=Bun.spawn([process.execPath,"-e",delayed],{stdout:"ignore",stderr:"ignore",stdin:"ignore"});
 writeFileSync(trace+".pids",JSON.stringify({parent:process.pid,child:child.pid}));
 process.stdout.write("real child ready for cancellation\n");
 await new Promise(resolve=>setTimeout(resolve,120000));
}
