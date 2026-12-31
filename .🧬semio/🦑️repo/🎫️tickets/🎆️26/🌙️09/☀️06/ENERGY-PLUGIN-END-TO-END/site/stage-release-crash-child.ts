import {stageRelease} from "./stage-release.ts";
await stageRelease(process.argv.slice(2), phase=>{if(phase==="after:commit"){console.log("CHECKPOINT committed");process.kill(process.pid,"SIGSTOP");}});
