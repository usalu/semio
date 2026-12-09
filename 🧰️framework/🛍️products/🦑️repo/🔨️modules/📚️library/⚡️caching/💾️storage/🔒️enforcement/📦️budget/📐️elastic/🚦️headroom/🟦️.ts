import {elasticGrowthCeilingV1,elasticGrowthV1,imageCapBytesV1,type ElasticRuleV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,messages=schema.definitions.Messages.const;
/** 🧾️ Why a headroom request is refused: the host cannot give the space, the image maximum is reached, a measurement or receipt is missing, the platform cannot grow in place, or running commands held the image for the whole bounded wait. */
export type ElasticHeadroomReasonV1=keyof typeof messages;
/** 🔬️ What a gate knows when its required free bytes are not there: the free bytes of the mounted image, its filesystem size, and the host volume it is backed by. */
export type ElasticHeadroomFactsV1=Readonly<{availableBytes:number;requiredBytes:number;imageBytes:number;hostFreeBytes:number|null|undefined;allocatedBytes:number;volumeBytes?:number}>;
/** 🛗️ The one decision of every headroom gate: admit, or grow the image to a target (retiring optional groups has already happened before a gate asks), or refuse because the host cannot give the space or the image maximum is reached. Pure and language-agnostic.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export type ElasticHeadroomPlanV1=Readonly<{kind:"admit"}|{kind:"grow";needBytes:number;targetBytes:number;addedBytes:number;hostFreeBytes:number;imageMaximumBytes:number}|{kind:"refuse";reason:"host-free"|"image-maximum"|"host-unknown"|"image-unknown";needBytes:number;hostFreeBytes:number|undefined;imageMaximumBytes:number}>;
/** 🛗️ Plans a headroom request against an elastic rule: it grows by at least the missing bytes (and by the rule's usual growth step when that is larger), bounded by the host free bytes less the rule's reserve and by the image maximum. */
export function elasticHeadroomPlanV1(rule:ElasticRuleV1,facts:ElasticHeadroomFactsV1):ElasticHeadroomPlanV1{
 const needBytes=facts.requiredBytes-facts.availableBytes,imageMaximumBytes=Math.min(rule.maximumBytes,imageCapBytesV1(process.platform,facts.volumeBytes));
 if(needBytes<=0)return Object.freeze({kind:"admit"});
 if(facts.hostFreeBytes==null)return Object.freeze({kind:"refuse",reason:"host-unknown",needBytes,hostFreeBytes:undefined,imageMaximumBytes});
 const capacity=facts.imageBytes+protocol.overheadBytes,align=rule.alignBytes,total=facts.hostFreeBytes+facts.allocatedBytes,hostBound=Math.max(0,total-Math.max(rule.growHostFreeFloorBytes,Math.floor(total*rule.growHostFreeFloorPercent/100))),ceiling=Math.floor(elasticGrowthCeilingV1(rule,facts.hostFreeBytes,facts.allocatedBytes,facts.volumeBytes)/align)*align,minimum=Math.ceil((capacity+needBytes)/align)*align;
 if(minimum>ceiling)return Object.freeze({kind:"refuse",reason:hostBound>=minimum?"image-maximum":"host-free",needBytes,hostFreeBytes:facts.hostFreeBytes,imageMaximumBytes});
 const targetBytes=Math.min(Math.max(minimum,elasticGrowthV1(rule,capacity,facts.hostFreeBytes,facts.allocatedBytes,facts.volumeBytes)),ceiling)-protocol.overheadBytes;
 return Object.freeze({kind:"grow",needBytes,targetBytes,addedBytes:targetBytes-facts.imageBytes,hostFreeBytes:facts.hostFreeBytes,imageMaximumBytes});
}
/** 🧗️ Renders the bilingual refusal of a headroom request; every text names the free bytes of the host and the image maximum. */
export function renderElasticHeadroomRefusalV1(reason:ElasticHeadroomReasonV1,values:Readonly<{partition:string;availableBytes:number;requiredBytes:number;hostFreeBytes:number|undefined;imageMaximumBytes:number}>):Readonly<{en:string;de:string}>{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,key:keyof typeof values)=>String(key==="partition"?values.partition:values[key]??"unknown"));
 return Object.freeze({en:fill(messages[reason].en),de:fill(messages[reason].de)});
}
/** 🪠️ The bilingual refusal of a headroom request that no growth can satisfy right now. */
export class ElasticHeadroomRefusedErrorV1 extends Error{
 readonly code="elastic-headroom-refused" as const;readonly reason:ElasticHeadroomReasonV1;readonly partition:string;readonly hostFreeBytes:number|undefined;readonly imageMaximumBytes:number;readonly en:string;readonly de:string;
 constructor(reason:ElasticHeadroomReasonV1,values:Parameters<typeof renderElasticHeadroomRefusalV1>[1]){
  const text=renderElasticHeadroomRefusalV1(reason,values);super(text.en+" | "+text.de);this.name="ElasticHeadroomRefusedErrorV1";this.reason=reason;this.partition=values.partition;this.hostFreeBytes=values.hostFreeBytes;this.imageMaximumBytes=values.imageMaximumBytes;this.en=text.en;this.de=text.de;
 }
}
/** 🪃️ The retryable signal of a gate that found its image short while it still held the image: the caller closes the image, grows it and asks again. */
export class ElasticHeadroomShortfallErrorV1 extends Error{
 readonly code="elastic-headroom-shortfall" as const;readonly partition:string;readonly requiredBytes:number;readonly availableBytes:number;
 constructor(partition:string,requiredBytes:number,availableBytes:number){super(`The "${partition}" cache image holds ${availableBytes} free bytes but ${requiredBytes} are required | Das Cache-Abbild "${partition}" hat ${availableBytes} freie Bytes, benötigt werden ${requiredBytes}`);this.name="ElasticHeadroomShortfallErrorV1";this.partition=partition;this.requiredBytes=requiredBytes;this.availableBytes=availableBytes;}
}
/** ⏱️ How long a gate waits for running commands to release the image, and how often it regrows before it gives up. */
export const ELASTIC_HEADROOM_PROTOCOL_V1=protocol;
