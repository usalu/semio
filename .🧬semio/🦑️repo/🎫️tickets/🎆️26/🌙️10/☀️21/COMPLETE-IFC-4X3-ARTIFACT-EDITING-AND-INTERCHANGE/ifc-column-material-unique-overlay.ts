/** 🆔 Proves the matched material relation GlobalId is unique among IFC roots. */
export function applyColumnMaterialUnique(source: string): string {
 const before='            if (materialAllowed) materialRelation = record.id;';
 const after=`            if (materialAllowed) {
              for (let ordinal = 0; ordinal < snapshot.entities.length; ordinal++) {
                if (ordinal % 512 === 0) await ifcCheckpoint(control, "column-material-guid", ordinal, snapshot.entities.length);
                const candidate = snapshot.entities[ordinal]!;
                if (candidate.complex?.length && (ifcIsSubtype(candidate.name, "IFCROOT") || candidate.complex.some(part => ifcIsSubtype(part.name, "IFCROOT")))) { materialAllowed = false; break; }
                if (candidate === record || !ifcIsSubtype(candidate.name, "IFCROOT")) continue;
                const globalId = declaredField(candidate, "GLOBALID").value;
                if (globalId?.kind === "string" && globalId.value === id.value) { materialAllowed = false; break; }
              }
              control.signal?.throwIfAborted();
              if (materialAllowed) materialRelation = record.id;
            }`;
 if(source.split(before).length!==2)throw Error("column.material-unique-seam");
 return source.replace(before,after);
}
