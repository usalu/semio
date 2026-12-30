import type{WidthCodeV1}from"../../../../../🕸️graph/🕰️generations/🧭️steering/🟨️.mjs";
import type{ReadMemorySampleV1}from"../../🔬️stall/🌳️tree/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📏️ The declared limits of the bound of a whole graph read: the schema file is the single source. */
export const GRAPH_READ_BOUND_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
export type GraphReadBoundPolicyV1=typeof GRAPH_READ_BOUND_POLICY_V1;

/** 🗣️ The bilingual lines of the bound, read from the schema file. */
export const GRAPH_READ_BOUND_TEXTS_V1=schema.definitions.Texts.const;

/** 📏️ What the server knows of the read at one decision: the memory sample of its tree (`../../🔬️stall/🌳️tree`), the largest worker measured in this read, the cores and the width published last. */
export type GraphReadBoundInputV1=Readonly<{sample:ReadMemorySampleV1;workerPeakMegabytes:number|undefined;cores:number;currentWidth:number|undefined}>;

/** 📏️ The answer: `none` (the host has room), `narrow` (width, hold and surplus children to shed) or `refuse` (stop it with the typed refusal `host-short`). */
export type GraphReadBoundVerdictV1=Readonly<{action:"none"|"narrow"|"refuse";code:WidthCodeV1;width:number;hold:boolean;shed:readonly number[];boundMegabytes:number;headroomWorkers:number;swapDepth:0|1|2}>;

const UNKNOWN_MEGABYTES=1e9;

/** 🌊️ Whether the swap of a host stands at the danger line of the bound: a running read computes nothing there, and none begins. A host that cannot say its swap is not full. */
export const graphReadSwapFullV1=(host:Readonly<{totalMegabytes?:number;swapUsedMegabytes?:number|null}>,policy:GraphReadBoundPolicyV1=GRAPH_READ_BOUND_POLICY_V1):boolean=>typeof host.totalMegabytes==="number"&&host.totalMegabytes>0&&typeof host.swapUsedMegabytes==="number"&&host.swapUsedMegabytes*10000>=host.totalMegabytes*policy.swapDangerBasisPoints;

/** 📏️ Judges the tree of a whole read against what the host really has, in the order: the pool width from the free memory and the largest worker (growing by at most `growStep`), the swap lines (guard narrows by `shrinkStep`, danger holds at the minimum), waiting foreground work, the heap bound of the parent (the minimum width; past the hard budget for `parentHardDecisions` decisions in a row the read ends with the typed reason `heapRefusal`, its stored owners stay: no process is restarted to drop memory, the live set is cut at the retainer), and the refusal of a host that is short with the read already at the minimum. Surplus children are shed, largest first, only while the swap is at a line or the free memory is below the floor.
 * @see ./🧬️schema/🔣️.json */
export function graphReadBoundV1(input:GraphReadBoundInputV1,policy:GraphReadBoundPolicyV1=GRAPH_READ_BOUND_POLICY_V1):GraphReadBoundVerdictV1{
 const{sample}=input,children=sample.children,count=children.length,held=children.reduce((sum,child)=>sum+child.megabytes,0);
 const available=Math.min(sample.availableMegabytes,UNKNOWN_MEGABYTES),peak=Math.max(policy.workerMinimumMegabytes,input.workerPeakMegabytes??policy.workerAssumedMegabytes);
 const headroom=Math.max(0,Math.floor((available+held-policy.floorMegabytes)/peak)),cap=Math.max(policy.minimumWidth,Math.min(policy.maximumWidth,input.cores));
 const total=sample.totalMegabytes,used=sample.swapUsedMegabytes,out=sample.swapOutMegabytesPerSecond;
 let depth:0|1|2=total!==undefined&&used!==undefined&&used!==null&&total>0?graphReadSwapFullV1(sample,policy)?2:used*10000>=total*policy.swapGuardBasisPoints?1:0:0;
 if(depth===0&&out!==undefined&&out!==null&&out>=policy.swapActiveMegabytesPerSecond)depth=1;
 const share=total!==undefined&&total>0?Math.min(policy.parentBoundMaximumMegabytes,Math.max(policy.parentBoundMinimumMegabytes,Math.floor(total*policy.parentBoundBasisPoints/10000))):policy.parentBoundMaximumMegabytes;
 const bound=Math.max(policy.parentBoundMinimumMegabytes,Math.min(share,sample.parentMegabytes+available-policy.floorMegabytes));
 const previous=input.currentWidth??Math.max(count,policy.minimumWidth);
 let width=Math.min(Math.max(policy.minimumWidth,Math.min(headroom,cap)),previous+policy.growStep),hold=false,code:WidthCodeV1=headroom<count?"headroom":"calm";
 if(depth===1){width=Math.min(width,Math.max(policy.minimumWidth,count-policy.shrinkStep));code="swap-guard";}
 if(depth===2){width=policy.minimumWidth;hold=true;code="swap-danger";}
 else if((sample.foregroundWaiting??0)>0){width=Math.min(width,policy.foregroundWidth);code="foreground";}
 const over=sample.parentMegabytes>=bound;
 if(over&&depth<2){width=policy.minimumWidth;code="heap-bound";}
 const answer=(action:GraphReadBoundVerdictV1["action"],why:WidthCodeV1,shed:readonly number[]=[]):GraphReadBoundVerdictV1=>({action,code:why,width,hold,shed,boundMegabytes:bound,headroomWorkers:headroom,swapDepth:depth});
 if(depth===2&&available<policy.hostShortAvailableMegabytes&&count<=policy.minimumWidth)return answer("refuse","host-short");
 const surplus=depth>=1||available<policy.floorMegabytes?[...children].sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid).slice(0,Math.max(0,count-width)).map(child=>child.pid):[];
 if(sample.parentMegabytes>=policy.parentHardMegabytes)return answer("refuse","heap-bound",surplus);
 return answer(code==="calm"?"none":"narrow",code,surplus);
}

/** 🗣️ One text of the bound in the language of the server. */
export function graphReadBoundTextV1(key:"refusal"|"heapRefusal"|"swapFull",fields:Readonly<Record<string,string|number>>,language:"en"|"de"):string{
 return GRAPH_READ_BOUND_TEXTS_V1[language][key].replace(/\{([a-z]+)\}/gu,(_token,name:string)=>String(fields[name]));
}

/** 🗣️ The progress line of one decision in the language of the server: the code, the width, what the host carries and what the read holds. */
export function graphReadBoundLineV1(verdict:GraphReadBoundVerdictV1,facts:Readonly<{peakMegabytes:number;sample:ReadMemorySampleV1;done:number;owners:number}>,language:"en"|"de",policy:GraphReadBoundPolicyV1=GRAPH_READ_BOUND_POLICY_V1):string{
 const texts=GRAPH_READ_BOUND_TEXTS_V1[language],fields:Record<string,string|number>={code:verdict.code,workers:verdict.width,hold:verdict.hold?texts.held:"",headroom:verdict.headroomWorkers,peak:facts.peakMegabytes,available:Math.min(Math.round(facts.sample.availableMegabytes),UNKNOWN_MEGABYTES),floor:policy.floorMegabytes,swap:facts.sample.swapUsedMegabytes??"-",total:facts.sample.totalMegabytes??"-",parent:Math.round(facts.sample.parentMegabytes),bound:verdict.boundMegabytes,done:facts.done,owners:facts.owners,why:texts.why[verdict.code]};
 return texts.line.replace(/\{([a-z]+)\}/gu,(_token,name:string)=>String(fields[name]));
}

/** 🔌️ What the tracker does to the world: it publishes the width, sheds children, says a line and stops the read. */
export type GraphReadBoundPortsV1=Readonly<{publish(width:Readonly<{workers:number;hold:boolean;code:WidthCodeV1}>):void;shed(pids:readonly number[]):void;say(line:string):void;stop(reason:Readonly<{en:string;de:string}>):void}>;

/** 📏️ The tracker of one read: keeps the largest worker measured in it, the width it published and when it last spoke, and turns every memory sample into the effects of one verdict. A decision that ends the read (`refuse`) is taken once. */
export function createGraphReadBoundV1(options:Readonly<{ports:GraphReadBoundPortsV1;language:"en"|"de";cores:number;now?:()=>number;policy?:GraphReadBoundPolicyV1}>){
 const now=options.now??Date.now,policy=options.policy??GRAPH_READ_BOUND_POLICY_V1;
 let peak:number|undefined,width:number|undefined,spoke=-Infinity,lastKey="",ended=false,streak=0;
 return Object.freeze({
  step(sample:ReadMemorySampleV1,owners:Readonly<{done:number;total:number}>|undefined):GraphReadBoundVerdictV1|undefined{
   if(ended)return undefined;
   for(const child of sample.children)peak=Math.max(peak??0,child.megabytes);
   const verdict=graphReadBoundV1({sample,workerPeakMegabytes:peak,cores:options.cores,currentWidth:width},policy);
   const facts={peakMegabytes:Math.max(policy.workerMinimumMegabytes,peak??policy.workerAssumedMegabytes),sample,done:owners?.done??0,owners:owners?.total??0},at=now(),key=verdict.code+":"+verdict.width+":"+verdict.hold;
   const heap=verdict.action==="refuse"&&verdict.code==="heap-bound";
   streak=heap?streak+1:0;
   if(verdict.action==="refuse"&&(!heap||streak>=policy.parentHardDecisions)){
    ended=true;
    const fields={parent:Math.round(sample.parentMegabytes),bound:verdict.boundMegabytes,hard:policy.parentHardMegabytes,decisions:streak,available:Math.round(Math.min(sample.availableMegabytes,UNKNOWN_MEGABYTES)),swap:sample.swapUsedMegabytes??"-",total:sample.totalMegabytes??"-",done:facts.done,owners:facts.owners},key2=heap?"heapRefusal" as const:"refusal" as const;
    options.ports.say(graphReadBoundTextV1(key2,fields,options.language));
    options.ports.stop({en:graphReadBoundTextV1(key2,fields,"en"),de:graphReadBoundTextV1(key2,fields,"de")});
    return verdict;
   }
   width=verdict.width;options.ports.publish({workers:verdict.width,hold:verdict.hold,code:verdict.code});
   if(verdict.shed.length>0)options.ports.shed(verdict.shed);
   if(key!==lastKey||at-spoke>=policy.reportMilliseconds){lastKey=key;spoke=at;options.ports.say(graphReadBoundLineV1(verdict,facts,options.language,policy));}
   return verdict;
  },
 });
}
