import {plugin} from "bun";
import {readFileSync} from "node:fs";

plugin({
 name:"readiness adoption diagnostic",
 setup(build){
  build.onLoad({filter:/🚦️ready\/(?:🧪️tests\/🧾️stage-completion\/)?🟦️\.ts$/u},({path})=>{
   let contents=readFileSync(path,"utf8");
   if(path.includes("🧾️stage-completion"))contents=contents.replace("let requested=0;","console.log('case',row);let requested=0;").replace("await runReadyV1({...last,disk:","await runReadyV1({...last,say:(line)=>console.log('readiness:',line),disk:");
   else if(process.env.SEMIO_ADOPTION_CONTROL==="1"){
    contents=contents.replace('if(degradedHeld&&inflight===null)done={...durable,...Object.fromEntries(stages.filter(stage=>degradedNow!.blocked.includes(stage.name)).map(stage=>[stage.name,stage.digest]))};','if(degradedHeld)for(const name of degradedNow!.blocked)done[name]=stages[names.indexOf(name)]!.digest;')
     .replace('const recent=readyMissingLaunchPredecessorV1(stages,forward,durable)===undefined?recentDone:undefined;','const recent=recentDone;')
     .replace('const launchWaitUntil=missing===undefined?null:degradedNow!.record.nextAttemptMs;','const launchWaitUntil=null;')
     .replace('lease,inflight,memoryOk:', 'lease,inflight:ports.inflight?.()??null,memoryOk:')
     .replace('const row=plan[decision.stageIndex]!;', 'let row=plan[decision.stageIndex]!;')
     .replace('let result:ReadyRunResultV1,watching=true;', 'let result:ReadyRunResultV1,watching=true,foreign=false;')
     .replace(/(ports\.timing\?\.\(\{stage:result\.stage,[^]*?timingWatchdogV1\(result\.watchdog\)\}\);)\s+continue;/u,'$1 const ended=plan.find(stage=>stage.name===result.stage);if(readyTerminalOutcomeV1(result)==="ok"||ended===undefined)continue;row=ended;foreign=true;')
     .replace('if(!result.detached&&!signal.aborted&&(outcome!=="ok"', 'if(!foreign&&!result.detached&&!signal.aborted&&(outcome!=="ok"');
   }
   return{contents,loader:"ts"};
  });
 }
});
