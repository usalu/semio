/** 📏️ Names the three numbers that decide when host blocks held by an image count as bloat. */
export type NativeImageReclaimRuleV1=Readonly<{reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number}>;
/** 🧲️ Decides whether an image holds host blocks it no longer uses: the host allocation exceeds the bytes used inside by at least the floor and by the ratio; while the host volume is nearly full the floor is an eighth of it and the ratio no longer applies, because every returned block counts. Pure and language-agnostic. */
export function nativeImageReclaimDueV1(rule:NativeImageReclaimRuleV1,allocatedBytes:number,usedBytes:number,hostFreeBytes:number):boolean{
 const tight=hostFreeBytes<rule.reclaimTightHostFreeBytes,floor=tight?Math.floor(rule.reclaimFloorBytes/8):rule.reclaimFloorBytes;
 return allocatedBytes-usedBytes>=floor&&(tight||allocatedBytes*100>=usedBytes*rule.reclaimRatioPercent);
}

export type CommandRunnerV1=(program:string,args:readonly string[],signal?:AbortSignal)=>Promise<string>;
/** ⏱️ A command of the image cycle that ended by its deadline or by cancellation, bilingual, naming the program and the seconds. */
export class NativeImageCommandInterruptedV1 extends Error{
 readonly program:string;readonly reason:"deadline"|"cancelled";
 constructor(program:string,args:readonly string[],reason:"deadline"|"cancelled",milliseconds:number){
  const text=[program,...args].join(" ").slice(0,200),seconds=Math.round(milliseconds/1000);
  super(reason==="deadline"?`Image command ${text} exceeded its deadline of ${seconds} s / Image-Befehl ${text} überschritt seine Frist von ${seconds} s`:`Image command ${text} was cancelled / Image-Befehl ${text} wurde abgebrochen`);
  this.name="NativeImageCommandInterruptedV1";this.program=program;this.reason=reason;
 }
}
/** ⏱️ Gives every command of the cycle (`hdiutil`, `diskutil`) the deadline `commandMilliseconds` of the protocol and cancellation by `signal`: a command that does not end in time or is cancelled rejects with {@link NativeImageCommandInterruptedV1}, and its child process is killed and reaped through the signal the runner receives, so a hung system tool never lives on after its deadline and attempts never pile up. The timer is injectable so the rule runs under a fake clock.
 * @see ../🧪️tests/🟦️.ts */
export function nativeImageBoundedRunnerV1(run:CommandRunnerV1,options:Readonly<{milliseconds:number;signal?:AbortSignal;setTimer?:(run:()=>void,milliseconds:number)=>unknown;clearTimer?:(timer:unknown)=>void}>):CommandRunnerV1{
 const milliseconds=options.milliseconds,setTimer=options.setTimer??((work,delay)=>setTimeout(work,delay)),clearTimer=options.clearTimer??(timer=>clearTimeout(timer as ReturnType<typeof setTimeout>));
 return(program,args,outer)=>new Promise<string>((resolve,reject)=>{
  if(options.signal?.aborted||outer?.aborted){reject(new NativeImageCommandInterruptedV1(program,args,"cancelled",0));return;}
  const child=new AbortController();let finished=false;
  const finish=(settle:()=>void,end?:unknown)=>{if(finished)return;finished=true;clearTimer(timer);options.signal?.removeEventListener("abort",abort);outer?.removeEventListener("abort",abort);if(end!==undefined)child.abort(end);settle();};
  const abort=()=>{const error=new NativeImageCommandInterruptedV1(program,args,"cancelled",0);finish(()=>reject(error),error);};
  const timer=setTimer(()=>{const error=new NativeImageCommandInterruptedV1(program,args,"deadline",milliseconds);finish(()=>reject(error),error);},milliseconds);
  options.signal?.addEventListener("abort",abort,{once:true});outer?.addEventListener("abort",abort,{once:true});
  run(program,args,child.signal).then(value=>finish(()=>resolve(value)),error=>finish(()=>reject(error)));
 });
}
