import {createHash} from "node:crypto";
const [ownerPath,identityPath,globPath,planPath,replayPath]=process.argv.slice(2);
const owner=await import(ownerPath!),{isGlobalGraphIdentityPathV1}=await import(identityPath!),{GlobV1}=await import(globPath!);
const bytes=await Bun.file(planPath!).bytes(),replay=await Bun.file(replayPath!).json();
if(createHash("sha256").update(bytes).digest("hex")!==replay.plan)throw Error("Received portable plan digest changed");
const {graph}=JSON.parse(new TextDecoder().decode(bytes));
const plan=owner.planBuildTasksV1(graph,{tasks:["@semio-tech/repo-client:dev"],args:["--version"],authority:"prototype"});
const paths:string[]=replay.changed.map((row:{path:string})=>row.path);
const taskInputs=Object.values(plan.tasks).map((task:any)=>{
 const inputs=owner.buildTaskInputsV1(graph,task);
 const files=inputs.filter((row:any)=>row.kind==="file");
 const patterns=files.map((row:any)=>({glob:new GlobV1(row.pattern),excluded:row.exclude}));
 return {task:task.id,matches:paths.filter(path=>patterns.some(row=>!row.excluded&&row.glob.match(path))&&!patterns.some(row=>row.excluded&&row.glob.match(path))),runtime:inputs.filter((row:any)=>row.kind==="runtime").map((row:any)=>row.command),contentClosures:inputs.filter((row:any)=>row.kind==="environment"&&row.name.startsWith("SEMIO_SOURCE_CLOSURE_")).map((row:any)=>row.name)};
});
console.log(JSON.stringify({tasks:taskInputs,globalIdentities:paths.filter(isGlobalGraphIdentityPathV1)},null,2));
