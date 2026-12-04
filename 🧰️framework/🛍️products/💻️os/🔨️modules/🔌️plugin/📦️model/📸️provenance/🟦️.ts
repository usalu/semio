import {isAbsolute,join,relative,sep} from "node:path";
import {realpath} from "node:fs/promises";
import {fileDigest} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {checkoutSnapshotProvesV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {cargoProvenanceRowsDigestV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

/** 🧾️ Checks component provenance against checkout evidence without issuing publication custody. */
export async function assertComponentCheckoutProvenanceV1(root:string,provenance:Readonly<{sources:readonly (readonly [string,string])[];sourceTreeDigest:string}>,signal?:AbortSignal,scope:"snapshot"|"live"="snapshot"):Promise<void>{
 signal?.throwIfAborted();if(!isAbsolute(root)||!Array.isArray(provenance.sources)||!provenance.sources.length||!/^[a-f0-9]{64}$/u.test(provenance.sourceTreeDigest))throw Error("Finite component checkout provenance required");
 const seen=new Set<string>();for(const row of provenance.sources){signal?.throwIfAborted();if(!Array.isArray(row)||row.length!==2||typeof row[0]!=="string"||typeof row[1]!=="string"||!row[0]||isAbsolute(row[0])||/[\\:\u0000-\u001f\u007f]/u.test(row[0])||row[0].split("/").some(part=>!part||part==="."||part==="..")||!/^[a-f0-9]{64}$/u.test(row[1])||seen.has(row[0]))throw Error("Canonical distinct component provenance rows required");seen.add(row[0]);}
 if(cargoProvenanceRowsDigestV1(provenance.sources)!==provenance.sourceTreeDigest)throw Error("Component provenance source digest mismatch");if(scope==="live"){
  const physical=await realpath(root);
  for(const [path,digest] of provenance.sources){signal?.throwIfAborted();const file=join(root,path);let actual:string;try{const resolved=await realpath(file),distance=relative(physical,resolved);if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Source escapes checkout");actual=await fileDigest(file,signal);}catch(error){signal?.throwIfAborted();throw Error("Component provenance differs from checkout",{cause:error});}if(actual!==digest)throw Error("Component provenance differs from checkout");}
 }else if(scope==="snapshot"){const proof=await checkoutSnapshotProvesV1(root,provenance.sources);signal?.throwIfAborted();if(proof.proved!==provenance.sources.length||proof.missing.length||proof.differing.length)throw Error("Component provenance differs from checkout");}else throw Error("Component checkout provenance scope required");
}
