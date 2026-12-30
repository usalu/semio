import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, type IfcIoControl } from "../🚪️io/step.ts";
import { declaredField } from "./model-fields.ts";
import { ifcProjectUnitLabels } from "./ifc-units.ts";
import { ifc4x3Catalog, ifcAttributeDeclarations, ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";

export type IfcMaterialAttribute = { name: string; value: string; unit?: string; precision?: "source" | "binary64" };
export type IfcMaterialNode = { id?: bigint; className: string; name?: string; description?: string; attributes: IfcMaterialAttribute[]; children: IfcMaterialNode[] };
export type IfcMaterialAssignment = { scope: "occurrence" | "type"; relationId: bigint; typeId?: bigint; typeRelationId?: bigint; material: IfcMaterialNode };
export type IfcMaterialInspection = { typeLayerReadOnly?:{occurrences:number}; occurrenceUnavailable?:boolean; directReadOnly?:{affected:number}; sharedReadOnly?:boolean; inherited?:{type:bigint;typeRelation:bigint}; renameable?:{revision:string;relation:bigint;material:bigint;value:string;occurrences?:number}; assignments: IfcMaterialAssignment[]; diagnostics: string[]; assignable?: boolean; reassignable?: { relation: bigint; expectedMaterial: bigint; revision?: string }; existingOnlyReplacement?: boolean; materialChoices?: readonly { id: bigint; name: string }[]; materialChoicesTruncated?: boolean };
export const isMaterialOccurrence = (entity?: IfcEntity) => !!entity && !entity.complex?.length && ifcIsSubtype(entity.name, "IFCELEMENT") && !ifcIsSubtype(entity.name, "IFCFEATUREELEMENT");
export const isBareMaterial = (entity?: IfcEntity) => !!entity && !entity.complex?.length && entity.name === "IFCMATERIAL";
export function validMaterialName(name: unknown): name is string {
  if (typeof name !== "string" || !name.trim()) return false;
  let count = 0;
  for (const char of name) { const code = char.codePointAt(0)!; if (++count > 255 || code >= 0xd800 && code <= 0xdfff) return false; }
  return true;
}

const scalarFields: Record<string, string[]> = {
  IFCMATERIAL: ["CATEGORY"],
  IFCMATERIALLAYER: ["LAYERTHICKNESS", "ISVENTILATED", "CATEGORY", "PRIORITY"],
  IFCMATERIALLAYERSETUSAGE: ["LAYERSETDIRECTION", "DIRECTIONSENSE", "OFFSETFROMLINE", "REFERENCEEXTENT"],
  IFCMATERIALPROFILE: ["PRIORITY", "CATEGORY"],
  IFCMATERIALPROFILESETUSAGE: ["CARDINALPOINT", "REFERENCEEXTENT"],
  IFCMATERIALPROFILESETUSAGETAPERING: ["CARDINALPOINT", "REFERENCEEXTENT"],
  IFCMATERIALCONSTITUENT: ["FRACTION", "CATEGORY"],
};
const childFields: Record<string, string[]> = {
  IFCMATERIALLAYERSETUSAGE: ["FORLAYERSET"], IFCMATERIALLAYERSET: ["MATERIALLAYERS"], IFCMATERIALLAYER: ["MATERIAL"],
  IFCMATERIALPROFILESETUSAGE: ["FORPROFILESET"], IFCMATERIALPROFILESETUSAGETAPERING: ["FORPROFILESET", "FORPROFILEENDSET"],
  IFCMATERIALPROFILESET: ["MATERIALPROFILES", "COMPOSITEPROFILE"], IFCMATERIALPROFILE: ["MATERIAL", "PROFILE"],
  IFCMATERIALCONSTITUENTSET: ["MATERIALCONSTITUENTS"], IFCMATERIALCONSTITUENT: ["MATERIAL"], IFCMATERIALLIST: ["MATERIALS"],
};
const lengthFields = new Set(["LAYERTHICKNESS", "OFFSETFROMLINE", "REFERENCEEXTENT"]);
const stringValue = (value?: IfcValue) => value?.kind === "string" ? value.value : undefined;
function scalar(value?: IfcValue): string | undefined {
  if (!value || value.kind === "unset" || value.kind === "derived") return;
  if (value.kind === "string" || value.kind === "enum") return value.value;
  if (value.kind === "integer") return String(value.value);
  if (value.kind === "real") return String(ifcNumber(value));
}

/** 📐 Prove the original project SI length unit for a profile label. */
async function iProfileLengthUnit(records:ReadonlyMap<bigint,IfcEntity>,project:IfcEntity|undefined,control:IfcIoControl):Promise<string>{
 if(!project||project.name!=="IFCPROJECT"||project.complex?.length)return "unresolved";
 const assignmentValue=declaredField(project,"UNITSINCONTEXT").value,assignment=assignmentValue?.kind==="reference"?records.get(assignmentValue.value):undefined;
 if(assignment?.name!=="IFCUNITASSIGNMENT"||assignment.complex?.length)return "unresolved";
 const members=declaredField(assignment,"UNITS").value;if(members?.kind!=="aggregate"||members.value.length<1||members.value.length>4096)return "unresolved";
 const seen=new Set<bigint>();let length:IfcEntity|undefined;
 for(const [index,value] of members.value.entries()){
  if(index&&index%256===0)await ifcCheckpoint(control,"i-profile-units",index,members.value.length);
  if(value.kind!=="reference"||seen.has(value.value))return "unresolved";seen.add(value.value);
  const unit=records.get(value.value);if(!unit||unit.complex?.length)return "unresolved";
  if(!ifcIsSubtype(unit.name,"IFCNAMEDUNIT")){if(unit.name!=="IFCDERIVEDUNIT"&&unit.name!=="IFCMONETARYUNIT")return "unresolved";continue;}
  const type=declaredField(unit,"UNITTYPE").value;if(type?.kind!=="enum"||!ifc4x3Catalog.types.IFCUNITENUM.members.includes(type.value))return "unresolved";
  if(type.value==="LENGTHUNIT"){if(length)return "unresolved";length=unit}
 }
 control.signal?.throwIfAborted();if(length?.name!=="IFCSIUNIT")return "unresolved";
 const dimension=length.args[0],name=declaredField(length,"NAME").value,prefix=declaredField(length,"PREFIX").value;
 if(dimension?.kind!=="derived"||name?.kind!=="enum"||name.value!=="METRE"||!prefix)return "unresolved";
 const prefixes:Record<string,string>={EXA:"Em",PETA:"Pm",TERA:"Tm",GIGA:"Gm",MEGA:"Mm",KILO:"km",HECTO:"hm",DECA:"dam",DECI:"dm",CENTI:"cm",MILLI:"mm",MICRO:"µm",NANO:"nm",PICO:"pm",FEMTO:"fm",ATTO:"am"};
 return prefix.kind==="unset"?"m":prefix.kind==="enum"?prefixes[prefix.value]??"unresolved":"unresolved";
}
/** 📏 Admit only the renderer-supported finite I-section shape fields. */
function iProfileDimensions(entity:IfcEntity):{name:string;value:string}[]|undefined{
 const declarations=ifcAttributeDeclarations(entity.name);if(entity.name!=="IFCISHAPEPROFILEDEF"||entity.complex?.length||!declarations||declarations.length!==entity.args.length)return;
 const names=["OVERALLWIDTH","OVERALLDEPTH","WEBTHICKNESS","FLANGETHICKNESS","FILLETRADIUS"] as const,domains=["IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCNONNEGATIVELENGTHMEASURE"];
 const type=declaredField(entity,"PROFILETYPE").value,edge=declaredField(entity,"FLANGEEDGERADIUS").value,slope=declaredField(entity,"FLANGESLOPE").value;if(type?.kind!=="enum"||type.value!=="AREA"||edge?.kind!=="unset"||slope?.kind!=="unset")return;
 const values:(number|undefined)[]=[];for(const [i,name] of names.entries()){const field=declaredField(entity,name),value=field.value;if(field.index<0||field.domain?.kind!=="named"||field.domain.name!==domains[i]||!value)return;if(i===4&&value.kind==="unset"){values.push(undefined);continue}if(value.kind!=="real"&&value.kind!=="integer")return;const n=value.kind==="real"?ifcNumber(value):Number(value.value);if(!Number.isFinite(n)||(i===4?n<0:n<=0))return;values.push(n)}
 const [width,depth,web,flange,fillet]=values as [number,number,number,number,number|undefined],radius=fillet??0;if(web>=width||2*flange>=depth||radius>0&&(radius>=(width-web)/2||radius>=(depth-2*flange)/2))return;
 return names.flatMap((name,i)=>values[i]===undefined?[]:[{name,value:String(values[i])}]);
}

/** 🧱 Inspect source-identified material associations without inferring visual styles or effective precedence. */
export async function inspectMaterials(snapshot: IfcSnapshot, product: bigint, control: IfcIoControl): Promise<IfcMaterialInspection> {
  const records = new Map<bigint, IfcEntity>(), relations: IfcEntity[] = [], types: IfcEntity[] = [];
  const materialChoices: { id: bigint; name: string }[] = [];
  const diagnostics: string[] = [], assignments: IfcMaterialAssignment[] = [];
  let project: IfcEntity | undefined, projects = 0, work = 0, materialChoicesTruncated = false;
  const issue = (message: string) => { if (diagnostics.length < 100) diagnostics.push(message); };
  const tick = async () => { if (++work % 512 === 0) await ifcCheckpoint(control, "material-inspection", work, 0); };
  control.signal?.throwIfAborted();
  for (const entity of snapshot.entities) {
    await tick();
    records.set(entity.id, entity);
    if (entity.name === "IFCMATERIAL" && !entity.complex?.length) {
      const name = stringValue(declaredField(entity, "NAME").value);
      if (validMaterialName(name)) {
        if (materialChoices.length < 10000) materialChoices.push({ id: entity.id, name });
        else materialChoicesTruncated = true;
      }
    }
    if (entity.name === "IFCPROJECT") { project = entity; projects++; }
    if (entity.name === "IFCRELASSOCIATESMATERIAL") relations.push(entity);
    if (entity.name === "IFCRELDEFINESBYTYPE") types.push(entity);
  }
  const units = await ifcProjectUnitLabels(records, projects === 1 ? project : undefined, control);
  let iProfileUnit:Promise<string>|undefined;
  const contains = async (relation: IfcEntity, id: bigint): Promise<boolean> => {
    const value = declaredField(relation, "RELATEDOBJECTS").value;
    if (value?.kind !== "aggregate") { issue(`#${relation.id}: invalid RelatedObjects`); return false; }
    let found = false;
    for (const item of value.value) { await tick(); if (item.kind === "reference" && item.value === id) { if (found) issue(`#${relation.id}: duplicate RelatedObjects member`); found = true; } else if (item.kind !== "reference") issue(`#${relation.id}: invalid RelatedObjects member`); }
    if (found && relation.complex?.length) issue(`#${relation.id}: complex relationship unsupported`);
    return found;
  };
  const direct = records.get(product);
  const supported = !!direct && !direct.complex?.length && ifcIsSubtype(direct.name, "IFCOBJECTDEFINITION");
  if (!supported) issue(`#${product}: unsupported material inspection owner`);
  const scopes: { scope: "occurrence" | "type"; id: bigint; typeRelationId?: bigint }[] = supported ? [{ scope: ifcIsSubtype(direct!.name, "IFCTYPEOBJECT") ? "type" : "occurrence", id: product }] : [];
  for (const relation of supported ? types : []) {
    if (!await contains(relation, product)) continue;
    const target = declaredField(relation, "RELATINGTYPE").value;
    if (target?.kind !== "reference" || !records.has(target.value) || !ifcIsSubtype(records.get(target.value)!.name, "IFCTYPEOBJECT")) { issue(`#${relation.id}: invalid RelatingType`); continue; }
    if (scopes.length < 257) scopes.push({ scope: "type", id: target.value, typeRelationId: relation.id });
    else issue(`#${product}: type relationship limit exceeded`);
  }
  if (scopes.length > 2) issue(`#${product}: multiple type relationships`);
  let visited = 0;
  const node = async (id: bigint, ancestry: Set<bigint>): Promise<IfcMaterialNode> => {
    await tick();
    const entity = records.get(id);
    const result: IfcMaterialNode = { id, className: entity?.name ?? "MISSING", attributes: [], children: [] };
    if (!entity) { issue(`#${id}: missing material reference`); return result; }
    if (ancestry.has(id) || ancestry.size >= 128 || ++visited > 10000) { issue(`#${id}: cyclic or excessive material hierarchy`); return result; }
    if (entity.complex?.length) { issue(`#${id}: complex material entity unsupported`); return result; }
    result.name = stringValue(declaredField(entity, "NAME").value) ?? stringValue(declaredField(entity, "LAYERSETNAME").value) ?? (ifcIsSubtype(entity.name, "IFCPROFILEDEF") ? stringValue(declaredField(entity, "PROFILENAME").value) : undefined);
    result.description = stringValue(declaredField(entity, "DESCRIPTION").value);
    if(entity.name==="IFCISHAPEPROFILEDEF"){const dimensions=iProfileDimensions(entity);if(!dimensions)issue(`#${id}: invalid or unsupported I profile dimensions`);else{const unit=await (iProfileUnit??=iProfileLengthUnit(records,projects===1?project:undefined,control));for(const field of dimensions)result.attributes.push({...field,unit})}}
    for (const name of scalarFields[entity.name] ?? []) {
      const field = declaredField(entity, name), value = scalar(field.value);
      if (value !== undefined) result.attributes.push({ name, value, ...(lengthFields.has(name) ? { unit: units.get("LENGTHUNIT") ?? "unresolved" } : {}) });
      else if (field.value && field.value.kind !== "unset" && field.value.kind !== "derived") issue(`#${id}: invalid ${name}`);
    }
    const path = new Set(ancestry); path.add(id);
    for (const name of childFields[entity.name] ?? []) {
      const value = declaredField(entity, name).value;
      if (!value || value.kind === "unset" || value.kind === "derived") {
        if (entity.name === "IFCMATERIALLAYER" && name === "MATERIAL") result.children.push({ className: "UNSET", attributes: [], children: [] });
        continue;
      }
      const items = value.kind === "aggregate" ? value.value : [value];
      for (const item of items) {
        await tick();
        if (visited >= 10000) { issue(`#${id}: material hierarchy limit exceeded`); break; }
        if (item.kind === "reference") result.children.push(await node(item.value, path));
        else issue(`#${id}: invalid ${name} reference`);
      }
    }
    return result;
  };
  for (const scope of scopes) {
    let count = 0;
    for (const relation of relations) {
      if (!await contains(relation, scope.id)) continue;
      count++;
      if (assignments.length >= 10000) { issue(`#${scope.id}: material association limit exceeded`); break; }
      const target = declaredField(relation, "RELATINGMATERIAL").value;
      if (target?.kind !== "reference") { issue(`#${relation.id}: invalid RelatingMaterial`); continue; }
      const material = await node(target.value, new Set());
      if (!scalarFields[material.className] && !childFields[material.className]) issue(`#${relation.id}: unsupported material select ${material.className}`);
      assignments.push({ scope: scope.scope, relationId: relation.id, ...(scope.scope === "type" ? { typeId: scope.id, typeRelationId: scope.typeRelationId } : {}), material });
    }
    if (count > 1) issue(`#${scope.id}: multiple material associations`);
  }
  control.signal?.throwIfAborted();
  const selected = records.get(product);
  const assignable = isMaterialOccurrence(selected) && !assignments.length && !diagnostics.length;
  let reassignable: IfcMaterialInspection["reassignable"];
  if (isMaterialOccurrence(selected) && !diagnostics.length && assignments.length === 1) {
    const assignment = assignments[0]!, relation = records.get(assignment.relationId), material = assignment.material.id;
    const related = relation && declaredField(relation, "RELATEDOBJECTS").value;
    if (assignment.scope === "occurrence" && material !== undefined && isBareMaterial(records.get(material)) && !relation?.complex?.length && related?.kind === "aggregate" && related.value.length === 1 && related.value[0]?.kind === "reference" && related.value[0].value === product) reassignable = { relation: assignment.relationId, expectedMaterial: material };
  }
  return { assignments, diagnostics, assignable, reassignable, materialChoices: reassignable ? materialChoices.filter(choice => choice.id !== reassignable!.expectedMaterial) : materialChoices, materialChoicesTruncated };
}
