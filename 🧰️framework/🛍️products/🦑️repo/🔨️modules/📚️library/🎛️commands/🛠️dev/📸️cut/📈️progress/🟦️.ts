type PhaseV1="copy"|"seal"|"reuse"|"verify";
type CheckpointV1=Readonly<{phase:PhaseV1;files:number}>;

/** 📈️ Publishes bounded, monotonic source-cut checkpoints through the owning invocation. */
export function sourceCutProgressV1(check:()=>void,publish:(command:string)=>Promise<void>,now:()=>number=()=>performance.now()){
 let pending:CheckpointV1|undefined,running:Promise<void>|undefined,failure:unknown,failed=false,last:CheckpointV1|undefined,latest:CheckpointV1|undefined,lastTime=-Infinity;
 const start=()=>{
  if(running||!pending||failed)return;
  const value=pending;pending=undefined;last=value;lastTime=now();
  running=Promise.resolve().then(()=>publish(`dev:playground:source-cut:${value.phase}:${value.files}`)).catch(error=>{failed=true;failure=error;}).finally(()=>{running=undefined;start();});
 };
 const retain=()=>{check();if(failed)throw failure;};
 return {
  report(phase:PhaseV1,files:number){
   retain();
   const prior=latest;
   if(prior?.phase===phase&&files<=prior.files)return;
   latest={phase,files};
   if(prior?.phase===phase&&now()-lastTime<1000){if(pending)pending=latest;return;}
   pending=latest;start();
  },
  async finish(){retain();if(latest&&(last?.phase!==latest.phase||last.files!==latest.files)){pending=latest;start();}while(running)await running;retain();},
 };
}
