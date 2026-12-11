import { homedir } from "node:os";
import { join } from "node:path";
import { readFileSync } from "node:fs";

const root=process.cwd(),module=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts"));
const limits=module.readLandOverlayVolumePolicyV1(),mount=module.landOverlayVolumePathsV1(homedir(),limits).mount;
const rows=limits.markers.map((marker:{path:string;text:string})=>{try{return {path:marker.path,exact:readFileSync(join(mount,marker.path),"utf8")===marker.text};}catch(error){return {path:marker.path,error:(error as NodeJS.ErrnoException).code};}});
console.log(JSON.stringify({marked:module.landOverlayVolumeMarkedV1(mount,limits),rows}));
