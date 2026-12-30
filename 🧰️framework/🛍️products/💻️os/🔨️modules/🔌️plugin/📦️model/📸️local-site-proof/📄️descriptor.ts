import {timingSafeEqual} from "node:crypto";

/** 🔐️ Requires the authored JSON and Pack bytes to be the exact bytes of a held local-site model. */
export function requireExactLocalSiteDescriptorV1(authored:Readonly<{json:Uint8Array;pack:Uint8Array}>,model:Readonly<{json:Uint8Array;pack:Uint8Array}>):void{
 for(const name of ["json","pack"] as const){
  const left=authored[name],right=model[name];
  if(!(left instanceof Uint8Array)||!(right instanceof Uint8Array)||left.length===0||left.length!==right.length||!timingSafeEqual(left,right))throw Error("Exact authored local-site descriptor required: "+name);
 }
}
