/** 🧾️ Requires the held descriptor pair to match its authored source byte for byte. */
export function requireExactLocalSiteDescriptorV1(
 authored:Readonly<{json:Uint8Array;pack:Uint8Array}>,
 held:Readonly<{json:Uint8Array;pack:Uint8Array}>,
):void {
 const same=(left:Uint8Array,right:Uint8Array):boolean=>{
  if(!(left instanceof Uint8Array)||!(right instanceof Uint8Array)||left.length!==right.length)return false;
  for(let index=0;index<left.length;index++)if(left[index]!==right[index])return false;
  return true;
 };
 if(!authored||!held||!same(authored.json,held.json)||!same(authored.pack,held.pack))
  throw Error("Exact authored local-site descriptor required");
}
