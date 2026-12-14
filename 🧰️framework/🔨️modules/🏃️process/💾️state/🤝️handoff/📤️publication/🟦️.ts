import{validateJsonSchemaSubset}from"../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};

export type PersistentStatePublicationActionV1="stage"|"install"|"finish-install"|"qualify-native"|"observe-data"|"bind-data"|"bind-outer"|"commit"|"settle"|"refuse";

type Observation=Readonly<{
 version:1;
 authority:"exact"|"foreign";
 stage:"absent"|"verified"|"foreign";
 backing:"absent"|"verified"|"owned"|"foreign";
 nativeReceipt:"absent"|"exact"|"foreign";
 dataBinding:"unobserved"|"original"|"destination"|"foreign";
 outerBinding:"absent"|"exact"|"foreign";
 charge:"reserved"|"committed"|"foreign";
}>;

/** 🔏️ Selects the next State publication action from reconciled durable observations. */
export function nextPersistentStatePublicationV1(value:unknown):PersistentStatePublicationActionV1{
 if(validateJsonSchemaSubset(schema,value,schema).length)throw Error("Closed State publication observation required");
 const {authority,stage,backing,nativeReceipt,dataBinding,outerBinding,charge}=value as Observation;
 if(authority!=="exact"||[stage,backing,nativeReceipt,dataBinding,outerBinding,charge].includes("foreign"))return"refuse";
 const nativeOwned=stage==="absent"&&backing==="owned"&&nativeReceipt==="exact";
 if(nativeOwned&&dataBinding==="destination"&&outerBinding==="exact")return charge==="committed"?"settle":"commit";
 if(charge!=="reserved"||outerBinding!=="absent")return"refuse";
 if(nativeOwned){
  if(dataBinding==="destination")return"bind-outer";
  return dataBinding==="original"?"bind-data":"observe-data";
 }
 if(nativeReceipt!=="absent"||dataBinding!=="unobserved"||backing==="owned")return"refuse";
 if(backing==="verified")return stage==="verified"?"finish-install":"qualify-native";
 return stage==="verified"?"install":"stage";
}
