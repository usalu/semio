import {statSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {copyOwnsV1,scratchCheckoutReasonV1,scratchCheckoutTextV1,type ScratchCheckoutFactsV1,type ScratchCheckoutReasonV1} from "../🧱️scratch-checkout/🟦️.ts";
import schema from "../🧱️scratch-checkout/🧬️schema/🔣️.json" with {type:"json"};
import {recordCollectorRemovalsV1} from "../📒️journal/🟦️.ts";

const policy=schema.const;
export type RemovalDoorFactsV1=Readonly<{checkout:string;also?:readonly string[];environment:Readonly<Record<string,string|undefined>>;temporary?:readonly string[];home?:string;record?:typeof recordCollectorRemovalsV1;write?:(line:string)=>void}>;

const checkoutAbove=(path:string):string|undefined=>{for(let at=resolve(path);;at=dirname(at)){try{if(statSync(join(at,policy.checkoutFolder)).isDirectory())return at;}catch{}if(dirname(at)===at)return undefined;}};

/** 🧭️ The checkouts of this process: the named workspace, the checkout its code came from and the one it stands in. */
export function processRemovalFactsV1(environment:Readonly<Record<string,string|undefined>>=process.env):RemovalDoorFactsV1{
 const code=resolve(import.meta.dirname,"../../../../../../../.."),stands=checkoutAbove(process.cwd());
 return{checkout:environment[policy.workspaceEnvironment]||code,also:[code,...stands===undefined?[]:[stands]],environment};
}

const guardFacts=(facts:RemovalDoorFactsV1):ScratchCheckoutFactsV1=>({workspace:facts.checkout,environment:facts.environment,...facts.also===undefined?{}:{also:facts.also},...facts.temporary===undefined?{}:{temporary:facts.temporary},...facts.home===undefined?{}:{home:facts.home}});
const said=new Set<string>();
const say=(what:string,reason:ScratchCheckoutReasonV1,facts:RemovalDoorFactsV1):void=>{
 const line=(["en","de"] as const).map(language=>scratchCheckoutTextV1(language,"skipped",reason,{what})).join(" / ");
 if(facts.write!==undefined){facts.write(line);return;}
 if(!said.has(line)){said.add(line);process.stderr.write(line+"\n");}
};

/** 🙋️ What an automatic remover asks before it starts: whether this checkout is a copy and the target is not its own, said once in one log line; it never throws, so the caller never fails. Without a target every copy skips. */
export function copySkipsRemovalV1(what:string,target?:string,facts:RemovalDoorFactsV1=processRemovalFactsV1()):boolean{
 const reason=scratchCheckoutReasonV1(guardFacts(facts));
 if(reason===undefined||target!==undefined&&copyOwnsV1(target,guardFacts(facts)))return false;
 say(what,reason,facts);
 return true;
}

/** 🚪️ The one door before a remover deletes or detaches one thing a collector chose: `false` means leave it. A real checkout may, and the removal is written to the collector journal; a copy may only remove its own. */
export function guardMachineRemovalV1(target:string,area:string,bytes:number|null=null,why:string=area,facts:RemovalDoorFactsV1=processRemovalFactsV1()):boolean{
 const reason=scratchCheckoutReasonV1(guardFacts(facts));
 if(reason===undefined){(facts.record??recordCollectorRemovalsV1)(facts.checkout,[{path:target,bytes,area,why}],facts.environment);return true;}
 if(copyOwnsV1(target,guardFacts(facts)))return true;
 say(area,reason,facts);
 return false;
}

/** 🚪️ The door of one mass removal below `base` (thousands of files a run): decided once, refused once, and one journal line with the count and the bytes when the run is closed. */
export function machineRemovalRunV1(base:string,area:string,why:string,facts?:RemovalDoorFactsV1):Readonly<{admit():boolean;removed(bytes:number):void;close():void}>{
 let admitted:boolean|undefined,own=false,checkout="",count=0,bytes=0,held:RemovalDoorFactsV1|undefined;
 return Object.freeze({
  admit:()=>admitted??=(()=>{
   held=facts??processRemovalFactsV1();checkout=held.checkout;
   const reason=scratchCheckoutReasonV1(guardFacts(held));
   if(reason===undefined)return true;
   if(own=copyOwnsV1(base,guardFacts(held)))return true;
   say(area,reason,held);
   return false;
  })(),
  removed:(size:number)=>{count++;bytes+=size;},
  close:()=>{
   if(count>0&&!own&&held!==undefined)(held.record??recordCollectorRemovalsV1)(checkout,[{path:base,bytes,area,why,count}],held.environment);
   count=0;bytes=0;
  },
 });
}
