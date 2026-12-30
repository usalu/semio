/** 🧱 Carries the already proved direct material through final admission without another await. */
function replace(source:string,before:string,after:string):string{if(source.split(before).length!==2)throw Error("column.material-final-sync-seam: "+before);return source.replace(before,after)}
export function applyMaterialFinalSync(source:string):string{
 source=replace(source,"  let materialRelation: bigint | undefined;","  let materialRelation: bigint | undefined;\n  let materialIdentity: bigint | undefined;");
 source=replace(source,"              if (materialAllowed) materialRelation = record.id;","              if (materialAllowed) { materialRelation = record.id; materialIdentity = proof.reassignable!.expectedMaterial; }");
 source=replace(source,"  const materialAssignment = section && materialRelation !== undefined && materialProof ? (await materialProof).reassignable : undefined;\n  return { product: productId, item: item.id, ...depth, ...(section && { section }), ...(materialAssignment && { materialAssignment: { relation: materialAssignment.relation, material: materialAssignment.expectedMaterial } }) };","  control.signal?.throwIfAborted();\n  const materialAssignment = section && materialRelation !== undefined && materialIdentity !== undefined ? { relation: materialRelation, material: materialIdentity } : undefined;\n  return { product: productId, item: item.id, ...depth, ...(section && { section }), ...(materialAssignment && { materialAssignment }) };");
 return source;
}
