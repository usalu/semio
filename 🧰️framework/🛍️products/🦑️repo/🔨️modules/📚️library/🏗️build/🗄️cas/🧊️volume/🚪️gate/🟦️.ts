import {existsSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {casVolumeImageV1} from "../🟦️.ts";

/** 🚪️ The declared protocol of the write gate of the host store volume (single source: the sibling schema document, definition `Gate`): how long a probe of the mount is trusted, when to ask again and the bilingual text of the refusal. */
export const CAS_VOLUME_GATE_V1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Gate.const)) as typeof schema.definitions.Gate.const);

/** 🚪️ The cheap flag in front of every write to the host store: `open()` is true while the store root is the mounted volume (or has no volume at all) and the answer of a probe holds for `probeMilliseconds`; `mark` lets the heal and the watcher state a fact at once, a wrong mark is corrected by the next probe. */
export type CasVolumeGateV1=Readonly<{open():boolean;mark(mounted:boolean):void}>;

/** 🏗️ Builds the gate from its ports: `applies` (a volume is owed at all), `mounted` (the root is that volume) and the clock; pure state, no I/O of its own. */
export function createCasVolumeGateV1(ports:Readonly<{applies:()=>boolean;mounted:()=>boolean;now?:()=>number}>):CasVolumeGateV1{
 const now=ports.now??Date.now;let flag=true,at:number|undefined;
 return Object.freeze({
  open(){const moment=now();if(at===undefined||moment-at>=CAS_VOLUME_GATE_V1.probeMilliseconds){flag=!ports.applies()||ports.mounted();at=moment;}return flag;},
  mark(mounted){flag=mounted;at=now();},
 });
}

/** 🔌️ The gate of a real store root: a volume is owed when its sparse bundle exists on macOS; mounted means the root sits on another device than its parent. */
export function createCasVolumeGateOfRootV1(root:string,platform:NodeJS.Platform=process.platform):CasVolumeGateV1{
 return createCasVolumeGateV1({applies:()=>platform==="darwin"&&existsSync(join(casVolumeImageV1(root),"Info.plist")),mounted:()=>{try{return statSync(root).dev!==statSync(dirname(root)).dev;}catch{return false;}}});
}

/** 🚫️ What a refused write answers: the seconds to wait and the bilingual text that names the root. */
export function casVolumeGateRefusalV1(root:string):Readonly<{retryAfterSeconds:number;text:string}>{
 const fill=(row:string)=>row.replace("{root}",root);
 return Object.freeze({retryAfterSeconds:CAS_VOLUME_GATE_V1.retryAfterSeconds,text:`${fill(CAS_VOLUME_GATE_V1.text.en)} / ${fill(CAS_VOLUME_GATE_V1.text.de)}`});
}
