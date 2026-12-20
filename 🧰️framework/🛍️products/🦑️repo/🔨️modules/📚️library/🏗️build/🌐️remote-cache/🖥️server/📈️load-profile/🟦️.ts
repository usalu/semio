import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;

/** 📈️ The numbers of the profile, as authored in `./🧬️schema/🔣️.json`. */
export const REMOTE_CACHE_LOAD_PROFILE_POLICY_V1=Object.freeze({...policy});

/** 📈️ The class of a request: `health` (the health route), `read` (GET and HEAD) or `write` (PUT, POST and DELETE) or `sealed` (an exchange of the sealed route, whose inner request is not visible before it is opened). */
export type RemoteCacheLoadClassV1="health"|"read"|"write"|"sealed";

/** 📈️ One observed request: its class, the milliseconds from arrival to the answer, the milliseconds of that spent waiting in the admission queue, the answered status and the running and queued requests when it arrived. */
export type RemoteCacheLoadSampleV1=Readonly<{klass:RemoteCacheLoadClassV1;milliseconds:number;waitedMilliseconds:number;status:number;active:number;queued:number}>;

/** 📈️ The summary of a window: per class the count and the latency percentiles (and the largest value), the count of 503 and 507 answers, the statuses, the peaks and the p95 of the queue wait. */
export type RemoteCacheLoadSummaryV1=Readonly<{count:number;classes:Readonly<Record<string,Readonly<{count:number;percentiles:Readonly<Record<string,number>>;maximum:number}>>>;statuses:Readonly<Record<string,number>>;refused:number;peakActive:number;peakQueued:number;waitP95:number}>;

const edges=policy.latencyEdgesMilliseconds;

/** 📈️ The upper edge of the bucket that holds the nearest rank `ceil(percent / 100 * n)` of the values (never above the largest value, which also answers for the open last bucket); `0` for no values.
 * @see ./🧪️tests/🐍️.py */
export function remoteCacheLoadPercentileV1(values:readonly number[],percent:number):number{
 if(values.length===0)return 0;
 const sorted=[...values].sort((left,right)=>left-right),rank=Math.max(1,Math.ceil(percent/100*sorted.length)),value=sorted[rank-1]!;
 const edge=edges.find(candidate=>value<=candidate),largest=sorted[sorted.length-1]!;
 return edge===undefined?largest:Math.min(edge,largest);
}

/** 📈️ Summarises the samples of one window.
 * @see ./🧪️tests/🐍️.py */
export function summariseRemoteCacheLoadV1(samples:readonly RemoteCacheLoadSampleV1[]):RemoteCacheLoadSummaryV1{
 const byClass=new Map<string,number[]>(),statuses:Record<string,number>={};let refused=0,peakActive=0,peakQueued=0;
 for(const sample of samples){
  const rows=byClass.get(sample.klass)??[];rows.push(sample.milliseconds);byClass.set(sample.klass,rows);
  statuses[String(sample.status)]=(statuses[String(sample.status)]??0)+1;
  if(sample.status===503||sample.status===507)refused++;
  peakActive=Math.max(peakActive,sample.active);peakQueued=Math.max(peakQueued,sample.queued);
 }
 const classes:Record<string,{count:number;percentiles:Record<string,number>;maximum:number}>={};
 for(const [klass,values] of [...byClass].sort((left,right)=>left[0]<right[0]?-1:1))classes[klass]={count:values.length,percentiles:Object.fromEntries(policy.percentiles.map(percent=>["p"+percent,remoteCacheLoadPercentileV1(values,percent)])),maximum:Math.max(...values)};
 return Object.freeze({count:samples.length,classes,statuses,refused,peakActive,peakQueued,waitP95:remoteCacheLoadPercentileV1(samples.map(sample=>sample.waitedMilliseconds),95)});
}

/** 🗣️ The log line of a summary in both languages. */
export function remoteCacheLoadLineV1(summary:RemoteCacheLoadSummaryV1,seconds:number):string{
 const fill=(language:"en"|"de"):string=>{
  const n=(value:number):string=>String(Math.round(value*10)/10);
  const classes=Object.entries(summary.classes).map(([klass,row])=>`${klass} ${row.count} (p50 ${n(row.percentiles.p50!)} p95 ${n(row.percentiles.p95!)} p99 ${n(row.percentiles.p99!)} max ${n(row.maximum)} ms)`).join(", "),statuses=Object.entries(summary.statuses).sort((left,right)=>left[0]<right[0]?-1:1).map(([status,count])=>`${status}:${count}`).join(" ");
  return texts[language].line.replace("{seconds}",String(seconds)).replace("{count}",String(summary.count)).replace("{rate}",(summary.count/Math.max(1,seconds)).toFixed(1)).replace("{classes}",classes).replace("{refused}",String(summary.refused)).replace("{active}",String(summary.peakActive)).replace("{queued}",String(summary.peakQueued)).replace("{wait}",String(summary.waitP95)).replace("{statuses}",statuses);
 };
 return `${fill("en")} / ${fill("de")}`;
}

/** 📈️ The profile of a running server: `observe` every answered request; once per window (checked at each observation and by `flush`) the summary is said through `report`. */
export interface RemoteCacheLoadProfileV1{observe(sample:RemoteCacheLoadSampleV1):void;flush():void}

/** 📈️ Creates the profile; `now` is the clock, `report` receives the lines (a failing report never reaches a request). */
export function createRemoteCacheLoadProfileV1(options:Readonly<{report:(line:string)=>void;windowMilliseconds?:number;now?:()=>number}>):RemoteCacheLoadProfileV1{
 const clock=options.now??Date.now,width=options.windowMilliseconds??policy.windowMilliseconds;
 let samples:RemoteCacheLoadSampleV1[]=[],began=clock();
 const say=(at:number):void=>{
  if(samples.length>0){const seconds=Math.max(1,Math.round((at-began)/1000)),line=remoteCacheLoadLineV1(summariseRemoteCacheLoadV1(samples),seconds);try{options.report(line);}catch{}}
  samples=[];began=at;
 };
 return Object.freeze({observe(sample:RemoteCacheLoadSampleV1){const at=clock();if(at-began>=width)say(at);samples.push(sample);},flush(){say(clock());}});
}
