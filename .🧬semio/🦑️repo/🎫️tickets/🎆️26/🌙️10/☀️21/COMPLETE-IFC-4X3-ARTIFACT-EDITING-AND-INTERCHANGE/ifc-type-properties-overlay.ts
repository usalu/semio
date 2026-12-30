import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const propertyFile=resolve(root,"properties.ts");
export const appFile=resolve(root,"app.ts");
const update=(source:string,before:string,after:string)=>{
  if(source.split(before).length!==2)throw new Error("Type property anchor changed: "+before.slice(0,80));
  return source.replace(before,after);
};

export function typePropertySource(source:string):string {
  source=update(source,'import { ifcAttributeDeclarations }','import { ifcAttributeDeclarations, ifcIsSubtype }');
  source=update(source,'shared: boolean; unit?: bigint;','shared: boolean; typeOwner?: bigint; unit?: bigint;');
  source=update(source,'const relationships = new Map<bigint, { owner: bigint; shared: boolean }>();','const relationships = new Map<bigint, { owner: bigint; shared: boolean; typeOwner?: bigint }>();\n  let typeOwner: bigint | null | undefined;');
  source=update(source,`    if (entity.name !== "IFCRELDEFINESBYPROPERTIES" || entity.complex?.length) continue;
    const target = declaredField(entity, "RELATINGPROPERTYDEFINITION").value;
    const related = declaredField(entity, "RELATEDOBJECTS").value;
    if (target?.kind !== "reference" || related?.kind !== "aggregate") continue;
    let contains = false, valid = true;
    for (const reference of related.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-relationships", scanned, 0);
      if (reference.kind !== "reference") valid = false;
      else if (reference.value === product) contains = true;
    }
    if (valid && contains) relationships.set(target.value, { owner: entity.id, shared: relationships.has(target.value) || related.value.length !== 1 });
  }
  const owners`,`    const inherited = entity.name === "IFCRELDEFINESBYTYPE";
    if ((!inherited && entity.name !== "IFCRELDEFINESBYPROPERTIES") || entity.complex?.length) continue;
    const target = declaredField(entity, inherited ? "RELATINGTYPE" : "RELATINGPROPERTYDEFINITION").value;
    const related = declaredField(entity, "RELATEDOBJECTS").value;
    if (related?.kind !== "aggregate" || (!inherited && target?.kind !== "reference")) continue;
    let count = 0, valid = true;
    for (const reference of related.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-relationships", scanned, 0);
      if (reference.kind !== "reference") valid = false;
      else if (reference.value === product) count++;
    }
    if (!count) continue;
    if (inherited) {
      typeOwner = typeOwner === undefined && valid && count === 1 && target?.kind === "reference" ? target.value : null;
    } else if (valid && target?.kind === "reference") {
      relationships.set(target.value, { owner: entity.id, shared: relationships.has(target.value) || related.value.length !== 1 });
    }
  }
  const type = typeof typeOwner === "bigint" ? byId.get(typeOwner) : undefined;
  if (type && !type.complex?.length && ifcIsSubtype(type.name, "IFCTYPEOBJECT")) {
    const sets = declaredField(type, "HASPROPERTYSETS").value;
    if (sets?.kind === "aggregate") {
      for (const set of sets.value) {
        if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-type-sets", scanned, 0);
        if (set.kind === "reference" && !relationships.has(set.value)) {
          relationships.set(set.value, { owner: type.id, shared: true, typeOwner: type.id });
        }
      }
    }
  }
  const owners`);
  source=update(source,'unit: unit.kind === "reference" ? unit.value : undefined, shared: false, quantity,','unit: unit.kind === "reference" ? unit.value : undefined, shared: relationship.shared, typeOwner: relationship.typeOwner, quantity,');
  return source;
}

export function typePropertyAppSource(source:string):string {
  source=update(source,'propertyShared: "Shared property",','propertyShared: "Shared property", propertyTypeOrigin: "Type",');
  source=update(source,'propertyShared: "Gemeinsam genutzte Eigenschaft",','propertyShared: "Gemeinsam genutzte Eigenschaft", propertyTypeOrigin: "Typ",');
  source=update(source,'  return setName + " · " + row.name;',`  const origin = row.typeOwner !== undefined && locale ? " · " + labels[locale].propertyTypeOrigin + " #" + row.typeOwner : "";
  return setName + " · " + row.name + origin;`);
  source=update(source,`  globalIdStatus.textContent = "";
  updateControls();
  refreshUnloadProtection();`,`  globalIdStatus.textContent = "";
  if (model?.source.edition === "IFC4X3_ADD2") {
    for (const option of propertySelector.options) {
      if (!/^\\d+$/u.test(option.value)) continue;
      const row = model.propertyById.get(BigInt(option.value));
      if (row?.typeOwner !== undefined) option.textContent = propertyLabel(row);
    }
  }
  updateControls();
  refreshUnloadProtection();`);
  return source;
}

export function register(){
  const sources=new Map([[propertyFile,typePropertySource(readFileSync(propertyFile,"utf8"))],[appFile,typePropertyAppSource(readFileSync(appFile,"utf8"))]]);
  plugin({name:"ifc-type-properties",setup(build){
    build.onLoad({filter:/(?:app|properties)[.]ts$/},({path})=>{
      const contents=sources.get(path);
      return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
    });
  }});
}
