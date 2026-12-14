import {parseBrowserActorActionRequestV1, type BrowserActorActionOwnerV1} from "../../🟦️.ts";
export type WitnessOfferV1=Readonly<{kind:"browser-actor-witness-offer";clientInstanceId:string;owner:BrowserActorActionOwnerV1;offerId:number;bytes:readonly number[]}>;
export type WitnessAnswerV1=Readonly<{kind:"browser-actor-witness-answer";clientInstanceId:string;owner:BrowserActorActionOwnerV1;offerId:number;accepted:boolean}>;
export type WitnessCancelV1=Readonly<{kind:"browser-actor-witness-cancel";clientInstanceId:string;owner:BrowserActorActionOwnerV1}>;
/** 🧬️ Admits exact bounded exchange data; owning ports provide authority. */
export function parseWitnessExchangeV1(value:unknown):WitnessOfferV1|WitnessAnswerV1|WitnessCancelV1{
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.getPrototypeOf(value)!==Object.prototype)throw Error("witness exchange: invalid record");const row=value as Record<string,unknown>;
 const offer=row.kind==="browser-actor-witness-offer",answer=row.kind==="browser-actor-witness-answer",cancel=row.kind==="browser-actor-witness-cancel";const keys=offer?["bytes","clientInstanceId","kind","offerId","owner"]:answer?["accepted","clientInstanceId","kind","offerId","owner"]:["clientInstanceId","kind","owner"];
 if((!offer&&!answer&&!cancel)||Object.keys(row).sort().join(",")!==keys.join(",")||typeof row.clientInstanceId!=="string"||!row.clientInstanceId||new TextEncoder().encode(row.clientInstanceId).length>256||(!cancel&&(typeof row.offerId!=="number"||!Number.isSafeInteger(row.offerId)||row.offerId<1))||row.owner===null||typeof row.owner!=="object"||Array.isArray(row.owner))throw Error("witness exchange: invalid owner");
 if(Object.getPrototypeOf(row.owner)!==Object.prototype||Object.keys(row.owner).sort().join(",")!=="actionSequence,activationGeneration,appChannelVersion,instanceId,scope,surfaceRevision,verifiedSurfaceId")throw Error("witness exchange: invalid exact owner");
 const request=parseBrowserActorActionRequestV1({...row.owner as object,kind:"browser-actor-action",payload:{kind:"app-command",bytes:[1]}});const {kind:_kind,payload:_payload,...owner}=request;const base={clientInstanceId:row.clientInstanceId,owner};
 if(cancel)return {kind:"browser-actor-witness-cancel",...base};
 if(offer){if(!Array.isArray(row.bytes)||row.bytes.length<1||row.bytes.length>4096||row.bytes.some(x=>typeof x!=="number"||!Number.isInteger(x)||x<0||x>255))throw Error("witness exchange: invalid bytes");return {kind:"browser-actor-witness-offer",...base,offerId:row.offerId as number,bytes:[...row.bytes]};}
 if(typeof row.accepted!=="boolean")throw Error("witness exchange: invalid answer");return {kind:"browser-actor-witness-answer",...base,offerId:row.offerId as number,accepted:row.accepted};
}

/** 📥️ Offers decoded guest witness data to the exact mailbox receiver. */
export async function acceptWitnessOfferV1(offer:WitnessOfferV1,receiver:{receiveCommitWitnessFragment(owner:BrowserActorActionOwnerV1,value:unknown):boolean;receiveCommitWitnessTerminal(owner:BrowserActorActionOwnerV1,value:unknown):Promise<boolean>}):Promise<boolean>{
 try{const value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(Uint8Array.from(offer.bytes)));if(value===null||typeof value!=="object"||!("kind" in value))return false;if(value.kind==="fragment")return receiver.receiveCommitWitnessFragment(offer.owner,value);if(value.kind==="terminal")return await receiver.receiveCommitWitnessTerminal(offer.owner,value);return false;}catch{return false;}
}
