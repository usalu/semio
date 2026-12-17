/** 🪪️ Parses a proposed replacement intent; authorization belongs to the mounted operation owner. */
export type ReplacementIntent = { readonly origin: { readonly receiver: number; readonly operation: string; readonly generation: string; readonly sequence: number; readonly attempt: number }; readonly clearInteractionDomains: readonly ["strokes", "points"] };
const record=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
const exact=(value:Record<string,unknown>,keys:readonly string[])=>Object.keys(value).length===keys.length&&keys.every(key=>Object.hasOwn(value,key));
const u32=(value:unknown):value is number=>typeof value==="number"&&Number.isInteger(value)&&value>=0&&value<=0xffff_ffff;
const u64=(value:unknown):value is string=>typeof value==="string"&&/^(0|[1-9][0-9]{0,19})$/.test(value)&&BigInt(value)<=0xffff_ffff_ffff_ffffn;
export function parseReplacementIntent(value:unknown):ReplacementIntent|undefined{
 if(!record(value)||!exact(value,["schema","origin","clearInteractionDomains"])||value.schema!=="semio.draw.owned-svg-replacement-intent.v1"||!record(value.origin)||!exact(value.origin,["receiver","operation","generation","sequence","attempt"]))return;
 const {receiver,operation,generation,sequence,attempt}=value.origin,domains=value.clearInteractionDomains;
 if(!u32(receiver)||!u64(operation)||!u64(generation)||!u32(sequence)||!u32(attempt)||!Array.isArray(domains)||domains.length!==2||domains[0]!=="strokes"||domains[1]!=="points")return;
 return {origin:{receiver,operation,generation,sequence,attempt},clearInteractionDomains:["strokes","points"]};
}
