import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{nativeImageShardCapBytesV1}from"../🧩️shard/🟦️.ts";
/** 🔄️ The authored rotation rule: the slack worth a rotation, the drain bound and the alignment of a split.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_ROTATION_V1=Object.freeze({...schema.definitions.Rule.const});
/** 📏️ What a rotation decision reads of one image and its host volume: the declared capacity, the host blocks of its backing file, the bytes used inside (`undefined` while it is not mounted), the free bytes of the host volume and the reserve the volume must keep. */
export type NativeImageRotationFactsV1=Readonly<{capacityBytes:number;allocatedBytes:number;usedBytes?:number;hostFreeBytes:number;hostReserveBytes:number}>;
/** 🧭️ What to do with an image: `keep` it (nothing to gain, not mounted or no images on the platform), `kick` it online (it is within the cap, so freed blocks can be unmapped), `rotate` it at the first quiescent moment (above the cap, it can never give blocks back) or `drain` it now (above the cap and the host is below its reserve: the exclusive turn is queued so builds finish and later ones wait). */
export type NativeImageRotationV1="keep"|"kick"|"rotate"|"drain";
/** 🪫️ The slack of an image worth acting on: the larger of the bytes floor and the percentage of its host allocation. Pure and language-agnostic. */
export function nativeImageRotationFloorBytesV1(allocatedBytes:number):number{return Math.max(NATIVE_IMAGE_ROTATION_V1.minimumSlackBytes,Math.ceil(allocatedBytes*NATIVE_IMAGE_ROTATION_V1.minimumSlackPercent/100));}
/** 🔄️ Decides how the host blocks of an image come back. An image without measurable use, on a platform without images or with less slack than its floor is kept; within the cap its blocks are unmapped online; above the cap they only return by retiring the image whole, at the first quiescent moment, or at once by draining while the host is below its reserve. Pure and language-agnostic. */
export function nativeImageRotationV1(platform:string,facts:NativeImageRotationFactsV1):NativeImageRotationV1{
 const cap=nativeImageShardCapBytesV1(platform);
 if(cap===0||facts.usedBytes===undefined||facts.allocatedBytes-facts.usedBytes<nativeImageRotationFloorBytesV1(facts.allocatedBytes))return"keep";
 if(facts.capacityBytes<=cap)return"kick";
 return facts.hostFreeBytes<facts.hostReserveBytes?"drain":"rotate";
}
/** ⏳️ The bound of the queued exclusive turn of a rotation: the drain bound while the verdict is `drain`, else 0 (one nonwaiting try). */
export function nativeImageRotationDrainMillisecondsV1(verdict:NativeImageRotationV1):number{return verdict==="drain"?NATIVE_IMAGE_ROTATION_V1.drainMilliseconds:0;}
/** 🧩️ Splits a wanted capacity into the fewest images that each stay within the cap of the platform: equal aligned shares, the last one never larger than the cap, together at least the wanted bytes. An empty want needs no image. Pure and language-agnostic. */
export function nativeImageRotationSplitV1(platform:string,wantBytes:number):readonly number[]{
 const align=NATIVE_IMAGE_ROTATION_V1.alignBytes,cap=Math.floor(nativeImageShardCapBytesV1(platform)/align)*align;
 if(cap<align||wantBytes<=0)return[];
 const count=Math.ceil(wantBytes/cap),share=Math.min(cap,Math.ceil(wantBytes/count/align)*align);
 return Object.freeze(Array.from({length:count},()=>share));
}
