import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {lstat,realpath} from "node:fs/promises";
import {fileDigest} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {readCheckoutSnapshotRowsV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {cargoProvenanceRowsDigestV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

/** 🧾️ Checks component provenance against checkout evidence without issuing publication custody. */
export async function assertComponentCheckoutProvenanceV1(root:string,provenance:Readonly<{sources:readonly (readonly [string,string|null])[];sourceTreeDigest:string}>,signal?:AbortSignal,scope:"snapshot"|"live"="snapshot"):Promise<void>{
 signal?.throwIfAborted();if(!isAbsolute(root)||!Array.isArray(provenance.sources)||!provenance.sources.length||!/^[a-f0-9]{64}$/u.test(provenance.sourceTreeDigest))throw Error("Finite component checkout provenance required");
 const seen=new Set<string>();for(const row of provenance.sources){signal?.throwIfAborted();if(!Array.isArray(row)||row.length!==2||typeof row[0]!=="string"||(row[1]!==null&&typeof row[1]!=="string")||!row[0]||isAbsolute(row[0])||/[\\:\u0000-\u001f\u007f]/u.test(row[0])||row[0].split("/").some(part=>!part||part==="."||part==="..")||(row[1]!==null&&!/^[a-f0-9]{64}$/u.test(row[1]))||seen.has(row[0]))throw Error("Canonical distinct component provenance rows required");seen.add(row[0]);}
 if(cargoProvenanceRowsDigestV1(provenance.sources)!==provenance.sourceTreeDigest)throw Error("Component provenance source digest mismatch");if(scope==="live"){
  const physical=await realpath(root);
  for(const [path,digest] of provenance.sources){signal?.throwIfAborted();const file=join(root,path);try{if(digest===null){await assertAbsentV1(physical,file);continue;}const resolved=await realpath(file),distance=relative(physical,resolved);if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Source escapes checkout");if(await fileDigest(file,signal)!==digest)throw Error("Source differs");}catch(error){signal?.throwIfAborted();throw Error("Component provenance differs from checkout",{cause:error});}}
 }else if(scope==="snapshot"){const rows=await readCheckoutSnapshotRowsV1(root),physical=await realpath(root);for(const [path,digest] of provenance.sources){signal?.throwIfAborted();if(digest===null){if(rows.has(path))throw Error("Component provenance differs from checkout");await assertAbsentV1(physical,join(root,path));}else if(rows.get(path)!==digest)throw Error("Component provenance differs from checkout");}}else throw Error("Component checkout provenance scope required");
}

/** 🚫️ Proves an absent path without following an ancestor outside the checkout. */
async function assertAbsentV1(physical:string,file:string):Promise<void>{
 const absent=async(path:string)=>{try{await lstat(path);return false;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return true;throw error;}};
 if(!await absent(file))throw Error("Source appeared");
 let parent=dirname(file);
 while(await absent(parent)){const next=dirname(parent);if(next===parent)throw Error("Source escapes checkout");parent=next;}
 const resolved=await realpath(parent),distance=relative(physical,resolved);
 if(distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Source escapes checkout");
 if(!await absent(file))throw Error("Source appeared");
}
