export type HandoffInputV1 = Readonly<{
  operation:"serve"|"rebuild"; phase:"building"|"serving";
  owner:string; witnessOwner:string; boot:string; witnessBoot:string; started:string; witnessStarted:string;
  cut:string; witnessCut:string; epoch:number; sampleEpoch:number; pid:number; witnessPid:number;
  sampleCount:number; minimumSamples:number; samplesStable:boolean;
  current:number; build:number; service:number; minimum:number; margin:number; sample:number|null;
  sampleAt:number; now:number; maxAge:number; workers:number; pending:number;
  sampleComplete:boolean; ready:boolean; artifacts:boolean; fenced:boolean; admitted:boolean; cancelled:boolean;
}>;
export type HandoffDecisionV1 = Readonly<{decision:"serve"|"build"|"wait"|"retain";reserved:number}>;

/** ⚖️ Models an owner-serialized transition; it does not issue a real grant. */
export function browserHandoffDecisionV1(x:HandoffInputV1):HandoffDecisionV1 {
  const retain=():HandoffDecisionV1=>({decision:"retain",reserved:x.current});
  const owned=x.owner===x.witnessOwner&&x.pid===x.witnessPid&&x.boot===x.witnessBoot&&x.started===x.witnessStarted&&x.cut===x.witnessCut;
  if(!owned||!x.fenced||x.cancelled)return retain();
  if(x.operation==="rebuild"){
    if(x.phase!=="serving")return retain();
    return x.admitted?{decision:"build",reserved:Math.max(x.current,x.build)}:{decision:"wait",reserved:x.current};
  }
  if(x.phase!=="building"||!x.ready||!x.artifacts||x.workers!==0||x.pending!==0||!x.sampleComplete||!x.samplesStable||x.sampleCount<x.minimumSamples)return retain();
  if(x.sample===null||x.sample<=0||x.sampleEpoch!==x.epoch||x.sampleAt>x.now||x.now-x.sampleAt>x.maxAge)return retain();
  if(x.service<x.minimum||x.service<x.sample+x.margin||x.service>x.current)return retain();
  return {decision:"serve",reserved:x.service};
}
