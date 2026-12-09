import diskRecoverySchema from "../../../../../../../🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../../../../📖️texts/🟦️.ts";

/** 📏️ Names the measured device and requested free bytes for one automatic pressure recovery. */
export type ImageRecoveryVolumeV1=Readonly<{version:1;device:number;requiredFreeBytes:number}>;
export const IMAGE_RECOVERY_VOLUME_ENV_V1=schema.$defs.ImageRecoveryEnvironment.const;
/** 🧾️ Reads an automatic image request without carrying a path or capability from its launcher. */
export function readImageRecoveryVolumeV1(text:string|undefined):ImageRecoveryVolumeV1|undefined{
 if(text===undefined)return undefined;
 if(text.length>160)throw refuseCachingV1("invalid","storage.bounded-image-recovery-volume-required");
 const value:unknown=JSON.parse(text);
 if(validateJsonSchemaSubset({$defs:schema.$defs,$ref:"#/$defs/ImageRecoveryVolume"},value).length)throw refuseCachingV1("invalid","storage.closed-image-recovery-volume-required");
 return Object.freeze(value as ImageRecoveryVolumeV1);
}
/** 💽️ Reads only the exact pressured device and bytes; a marker or claimed pressure grants no authority. */
export function meetsImageRecoveryPressureV1(observed:Readonly<{device:number;availableBytes:number;totalBytes:number}>,request:ImageRecoveryVolumeV1):boolean{
 return observed.device===request.device&&observed.availableBytes<request.requiredFreeBytes&&request.requiredFreeBytes<=observed.totalBytes;
}

export type ImageReclaimSkipReasonV1=(typeof schema.$defs.ImageReclaimSkipReason.enum)[number];
export const imageSlack=diskRecoverySchema.definitions.ImageSlack.const;
export type ImageRecoveryMeasurementV1=Readonly<{device:number;mountDevice:number;availableBytes:number;totalBytes:number;allocatedBytes:number;usedBytes:number}>;
/** 🔎️ Requires current host pressure and mounted slack on the originally pressured device before automatic recovery. */
export function isImageRecoveryStillDueV1(measured:ImageRecoveryMeasurementV1,request:ImageRecoveryVolumeV1):boolean{
 return imageRecoverySkipReasonV1(measured,request)===undefined;
}

/** 🧭️ Qualifies the measured backing against the requested device, pressure and slack. */
export function imageRecoverySkipReasonV1(value:ImageRecoveryMeasurementV1,request:ImageRecoveryVolumeV1):ImageReclaimSkipReasonV1|undefined{
 if(!value||![value.device,value.mountDevice,value.availableBytes,value.totalBytes,value.allocatedBytes,value.usedBytes].every(number=>Number.isSafeInteger(number)&&number>=0))return "measurement-unavailable";
 if(!request||request.version!==1||!Number.isSafeInteger(request.device)||request.device<0||!Number.isSafeInteger(request.requiredFreeBytes)||request.requiredFreeBytes<=0)return "recovery-pressure-unconfirmed";
 if(value.device!==request.device)return "recovery-device-mismatch";
 if(value.mountDevice===value.device)return "backing-unavailable";
 if(value.availableBytes>value.totalBytes||!meetsImageRecoveryPressureV1(value,request))return "recovery-pressure-unconfirmed";
 const slack=Math.max(0,value.allocatedBytes-value.usedBytes-imageSlack.filesystemOverheadBytes),percent=Math.floor(value.allocatedBytes/100)*imageSlack.minimumSlackPercent+Math.ceil(value.allocatedBytes%100*imageSlack.minimumSlackPercent/100);
 if(slack<Math.max(imageSlack.minimumSlackBytes,percent))return "recovery-slack-insufficient";
}
