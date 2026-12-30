/** 🧱 Admits one proven direct bare material without changing the material. */
function replace(source: string, before: string, after: string): string {
 if(source.split(before).length!==2)throw Error("column.material-seam: "+before);
 return source.replace(before,after);
}
export function applyColumnMaterial(source: string): string {
 source=replace(source,'import { declaredField, entityValues } from "./model-fields.ts";','import { declaredField, entityValues } from "./model-fields.ts";\nimport { inspectMaterials, isBareMaterial, validMaterialName } from "./material-inspector.ts";\nimport { ifcAttributeDeclarations } from "../🧬️schema/📚️catalog/🟦️.ts";');
 source=replace(source,'  const productReferences = new Map<bigint, number>();','  const productReferences = new Map<bigint, number>();\n  let materialRelation: bigint | undefined;\n  let materialProof: ReturnType<typeof inspectMaterials> | undefined;');
 source=replace(source,'        const related = record.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE" && !record.complex?.length ? declaredField(record, "RELATEDELEMENTS").value : undefined;',`        let materialAllowed = false;
        if (record.name === "IFCRELASSOCIATESMATERIAL" && !record.complex?.length) {
          const materialField = declaredField(record, "RELATINGMATERIAL").value;
          const material = materialField?.kind === "reference" ? byId.get(materialField.value) : undefined;
          const id = declaredField(record, "GLOBALID").value, owner = declaredField(record, "OWNERHISTORY").value;
          const optionalText = (value: IfcValue | undefined) => value?.kind === "unset" || value?.kind === "string";
          const declarations = ifcAttributeDeclarations(record.name), materialDeclarations = material && ifcAttributeDeclarations(material.name);
          if (materialRelation === undefined && declarations?.length === record.args.length && materialDeclarations?.length === material?.args.length &&
              id?.kind === "string" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(id.value) && owner?.kind === "unset" &&
              optionalText(declaredField(record, "NAME").value) && optionalText(declaredField(record, "DESCRIPTION").value) && isBareMaterial(material) &&
              validMaterialName(declaredField(material!, "NAME").value?.kind === "string" ? (declaredField(material!, "NAME").value as {kind:"string";value:string}).value : undefined) &&
              optionalText(declaredField(material!, "DESCRIPTION").value) && optionalText(declaredField(material!, "CATEGORY").value)) {
            const proof = await (materialProof ??= inspectMaterials(snapshot, productId, control));
            materialAllowed = proof.reassignable?.relation === record.id && proof.reassignable.expectedMaterial === material?.id;
            if (materialAllowed) materialRelation = record.id;
          }
        }
        const related = !record.complex?.length ? record.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE" ? declaredField(record, "RELATEDELEMENTS").value : materialAllowed ? declaredField(record, "RELATEDOBJECTS").value : undefined : undefined;`);
 return source;
}
