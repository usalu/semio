const [, , watch, work, ...args]=process.argv;
const {restoreDrawTraversal}=await import(watch);
await restoreDrawTraversal();
let restoring=false;
const timer=setInterval(async()=>{if(restoring)return;restoring=true;try{await restoreDrawTraversal();}finally{restoring=false;}},75);
const task=Bun.spawn(["repo","cargo",...args],{cwd:work,env:process.env,stdout:"inherit",stderr:"inherit",stdin:"ignore"});
const cancel=()=>{task.kill("SIGINT");};
process.once("SIGINT",cancel);
try {process.exitCode=await task.exited;}finally{clearInterval(timer);process.off("SIGINT",cancel);}
