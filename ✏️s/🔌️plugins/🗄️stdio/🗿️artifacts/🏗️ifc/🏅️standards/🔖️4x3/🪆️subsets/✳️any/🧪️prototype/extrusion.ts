import { ifcIsSubtype, type IfcTypeExpression } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, type IfcIoControl } from "../🚪️io/step.ts";
import { declaredField, entityValues } from "./model-fields.ts";
import { inspectMaterials, isBareMaterial, validMaterialName } from "./material-inspector.ts";
import { ifcAttributeDeclarations } from "../🧬️schema/📚️catalog/🟦️.ts";
import { ifcNormalizeDirection } from "../🚪️io/geometry.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";

type Dimension = { index: number; domain: IfcTypeExpression; value: number };
export type BeamSection = { profile: bigint; width: Dimension; height: Dimension };
export type ExtrusionDepth = Dimension & { product: bigint; item: bigint; section?: BeamSection; roundColumn?: { profile: bigint; radius: Dimension }; hollowColumn?: { profile: bigint; radius: number; thickness: number }; materialAssignment?: { relation: bigint; material: bigint } };

function oneReference(value: IfcValue | undefined, aggregate = false): bigint | undefined {
  const child = aggregate ? (value?.kind === "aggregate" && value.value.length === 1 ? value.value[0] : undefined) : value;
  return child?.kind === "reference" ? child.value : undefined;
}

function dimension(entity: IfcEntity, name: string): Dimension | undefined {
  const { index, domain, value } = declaredField(entity, name);
  if (!domain || value?.kind !== "real") return;
  const number = ifcNumber(value);
  if (Number.isFinite(number) && number > 0) return { index, domain, value: number };
}

/** 📐 Prove the selected product owns a single direct extrusion before exposing its depth. */
export async function inspectExtrusionDepth(snapshot: IfcSnapshot, productId: bigint, renderedItem: bigint, control: IfcIoControl, beamDuplicateMaterial = false, slabDuplicate = false, wallDimensions = false): Promise<ExtrusionDepth | undefined> {
  const byId = new Map<bigint, IfcEntity>();
  for (const [index, entity] of snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "extrusion-entities", index, snapshot.entities.length);
    byId.set(entity.id, entity);
  }
  const product = byId.get(productId);
  if (!product || product.complex?.length || !ifcIsSubtype(product.name, "IFCPRODUCT")) return undefined;
  const shape = byId.get(oneReference(declaredField(product, "REPRESENTATION").value) ?? 0n);
  if (!shape || shape.name !== "IFCPRODUCTDEFINITIONSHAPE" || shape.complex?.length) return undefined;
  const representation = byId.get(oneReference(declaredField(shape, "REPRESENTATIONS").value, true) ?? 0n);
  if (!representation || representation.name !== "IFCSHAPEREPRESENTATION" || representation.complex?.length) return undefined;
  const itemId = oneReference(declaredField(representation, "ITEMS").value, true);
  if (itemId !== renderedItem) return undefined;
  const item = byId.get(itemId);
  if (!item || item.name !== "IFCEXTRUDEDAREASOLID" || item.complex?.length) return undefined;
  const vector = (value: IfcValue | undefined) => {
    const direction = byId.get(oneReference(value) ?? 0n);
    if (!direction || direction.name !== "IFCDIRECTION" || direction.complex?.length || direction.args.length !== 1) return;
    const ratios = declaredField(direction, "DIRECTIONRATIOS").value;
    if (ratios?.kind !== "aggregate" || ratios.value.length !== 3) return;
    const values = ratios.value.map(v => v.kind === "real" || v.kind === "integer" ? ifcNumber(v) : NaN);
    return values.every(Number.isFinite) ? values : undefined;
  };
  const uprightAxis = (axis: IfcEntity | undefined) => {
    if (axis?.name !== "IFCAXIS2PLACEMENT3D" || axis.complex?.length || axis.args.length !== 3) return false;
    const point = byId.get(oneReference(declaredField(axis, "LOCATION").value) ?? 0n);
    if (point?.name !== "IFCCARTESIANPOINT" || point.complex?.length || point.args.length !== 1) return false;
    const coords = declaredField(point, "COORDINATES").value;
    if (coords?.kind !== "aggregate" || coords.value.length !== 3 || !coords.value.every(v => (v.kind === "real" || v.kind === "integer") && Number.isFinite(ifcNumber(v)) && Math.abs(ifcNumber(v)) <= 1e100)) return false;
    const z = declaredField(axis, "AXIS").value, x = declaredField(axis, "REFDIRECTION").value;
    if ((z?.kind === "unset") !== (x?.kind === "unset")) return false;
    const zv = z?.kind === "unset" ? [0, 0, 1] : vector(z), xv = x?.kind === "unset" ? [1, 0, 0] : vector(x);
    if (!zv || !xv || zv[0] !== 0 || zv[1] !== 0 || zv[2] !== 1 || xv[2] !== 0) return false;
    const scale = Math.max(Math.abs(xv[0]!), Math.abs(xv[1]!));
    if (!Number.isFinite(scale) || scale < 1e-100 || scale > 1e100) return false;
    const normalized = ifcNormalizeDirection([xv[0]!, xv[1]!, 0]);
    return normalized.every(Number.isFinite) && normalized[2] === 0;
  };
  const direction = vector(declaredField(item, "EXTRUDEDDIRECTION").value);
  let columnSafe = product.name === "IFCCOLUMN" && !!direction && direction[0] === 0 && direction[1] === 0 && direction[2] === 1 && declaredField(item, "POSITION").value?.kind === "unset";
  const context = byId.get(oneReference(declaredField(representation, "CONTEXTOFITEMS").value) ?? 0n);
  const contextDimension = context && declaredField(context, "COORDINATESPACEDIMENSION").value;
  if (context?.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT" || context.complex?.length || contextDimension?.kind !== "integer" || contextDimension.value !== 3n || !uprightAxis(byId.get(oneReference(declaredField(context, "WORLDCOORDINATESYSTEM").value) ?? 0n))) columnSafe = false;
  let placement = oneReference(declaredField(product, "OBJECTPLACEMENT").value);
  const visited = new Set<bigint>();
  while (columnSafe && placement !== undefined) {
    if (visited.has(placement) || visited.size >= 128) { columnSafe = false; break; }
    visited.add(placement);
    const local = byId.get(placement);
    if (local?.name !== "IFCLOCALPLACEMENT" || local.complex?.length || local.args.length !== 2 || !uprightAxis(byId.get(oneReference(declaredField(local, "RELATIVEPLACEMENT").value) ?? 0n))) { columnSafe = false; break; }
    const parent = declaredField(local, "PLACEMENTRELTO").value;
    if (parent?.kind !== "unset" && parent?.kind !== "reference") { columnSafe = false; break; }
    placement = oneReference(parent);
  }
  if (!visited.size) columnSafe = false;
  const depth = dimension(item, "DEPTH");
  if (!depth) return;
  const profile = (product.name === "IFCBEAM" || columnSafe || product.name === "IFCSLAB" && slabDuplicate || product.name === "IFCWALL" && wallDimensions) ? byId.get(oneReference(declaredField(item, "SWEPTAREA").value) ?? 0n) : undefined;
  const profileType = profile && declaredField(profile, "PROFILETYPE").value;
  const rectangle = profile?.name === "IFCRECTANGLEPROFILEDEF" && !profile.complex?.length &&
    profileType?.kind === "enum" && profileType.value === "AREA" ? profile : undefined;
  const width = rectangle && dimension(rectangle, "XDIM"), height = rectangle && dimension(rectangle, "YDIM");
  const circle = columnSafe && profile?.name === "IFCCIRCLEPROFILEDEF" && profile.args.length === 4 && !profile.complex?.length && profileType?.kind === "enum" && profileType.value === "AREA" && dimension(profile, "RADIUS") ? profile : undefined;
  const outer = profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" ? dimension(profile,"RADIUS") : undefined;
  const thickness = profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" ? dimension(profile,"WALLTHICKNESS") : undefined;
  const hollow = columnSafe && profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" && profile.args.length === 5 && !profile.complex?.length && profileType?.kind === "enum" && profileType.value === "AREA" && outer && thickness && thickness.value < outer.value ? profile : undefined;
  const sectionProfile = rectangle ?? circle ?? hollow;
  let ownedProfile = 0, sharedProfile = false;
  const owners = new Map([[shape.id, product.id], [representation.id, shape.id], [item.id, representation.id]]);
  const seen = new Set<bigint>();
  let scanned = 0;
  const productReferences = new Map<bigint, number>();
  let relationshipSafe = columnSafe || (product.name === "IFCBEAM" && beamDuplicateMaterial);
  let materialRelation: bigint | undefined;
  let materialIdentity: bigint | undefined;
  let materialProof: ReturnType<typeof inspectMaterials> | undefined;
  for (const record of snapshot.entities) {
    for (const value of entityValues(record)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "extrusion-references", scanned, 0);
      if (value.kind !== "reference") continue;
      if (relationshipSafe && value.value === productId) {
        let materialAllowed = false;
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
            if (materialAllowed) {
              for (let ordinal = 0; ordinal < snapshot.entities.length; ordinal++) {
                if (ordinal % 512 === 0) await ifcCheckpoint(control, "column-material-guid", ordinal, snapshot.entities.length);
                const candidate = snapshot.entities[ordinal]!;
                if (candidate.complex?.length && (ifcIsSubtype(candidate.name, "IFCROOT") || candidate.complex.some(part => ifcIsSubtype(part.name, "IFCROOT")))) { materialAllowed = false; break; }
                if (candidate === record || !ifcIsSubtype(candidate.name, "IFCROOT")) continue;
                const globalId = declaredField(candidate, "GLOBALID").value;
                if (globalId?.kind === "string" && globalId.value === id.value) { materialAllowed = false; break; }
              }
              control.signal?.throwIfAborted();
              if (materialAllowed) { materialRelation = record.id; materialIdentity = proof.reassignable!.expectedMaterial; }
            }
          }
        }
        const related = !record.complex?.length ? record.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE" ? declaredField(record, "RELATEDELEMENTS").value : materialAllowed ? declaredField(record, "RELATEDOBJECTS").value : undefined : undefined;
        let matches = 0;
        if (related?.kind === "aggregate") for (const v of related.value) {
          if (++scanned % 1024 === 0) await ifcCheckpoint(control, "extrusion-references", scanned, 0);
          if (v === value) { matches = 1; break; }
        }
        const references = (productReferences.get(record.id) ?? 0) + 1;
        productReferences.set(record.id, references);
        if (matches !== 1 || references !== 1) { relationshipSafe = false; if (product.name === "IFCCOLUMN") columnSafe = false; }
      }
      if (value.value === sectionProfile?.id) {
        if (record.id === item.id) ownedProfile++;
        else sharedProfile = true;
      }
      const owner = owners.get(value.value);
      if (owner === undefined) continue;
      if (owner !== record.id || seen.has(value.value)) return undefined;
      seen.add(value.value);
    }
  }
  if (seen.size !== owners.size) return undefined;
  control.signal?.throwIfAborted();
  if (sectionProfile) {
    for (const args of [snapshot.header.fileDescription, snapshot.header.fileName, snapshot.header.fileSchema]) {
      for (const value of entityValues({ id: 0n, name: "", args, complex: [] })) {
        if (++scanned % 1024 === 0) await ifcCheckpoint(control, "extrusion-references", scanned, 0);
        if (value.kind === "reference" && (value.value === sectionProfile.id || (product.name === "IFCSLAB" && slabDuplicate || product.name === "IFCWALL" && wallDimensions) && (value.value === shape.id || value.value === representation.id || value.value === item.id || value.value === productId))) sharedProfile = true;
        if (value.kind === "reference" && (value.value === productId || value.value === materialRelation)) { relationshipSafe = false; if (product.name === "IFCCOLUMN") columnSafe = false; }
      }
    }
  }
  const section = rectangle && (product.name !== "IFCCOLUMN" || columnSafe) && width && height && ownedProfile === 1 && !sharedProfile
    ? { profile: rectangle.id, width, height }
    : undefined;
  const roundColumn = circle && columnSafe && ownedProfile === 1 && !sharedProfile
    ? { profile: circle.id, radius: dimension(circle, "RADIUS")! }
    : undefined;
  const hollowColumn = hollow && columnSafe && ownedProfile === 1 && !sharedProfile
    ? { profile: hollow.id, radius: outer!.value, thickness: thickness!.value }
    : undefined;
  if (product.name === "IFCCOLUMN" && !section && !roundColumn && !hollowColumn) return undefined;
  control.signal?.throwIfAborted();
  const materialAssignment = section && relationshipSafe && materialRelation !== undefined && materialIdentity !== undefined ? { relation: materialRelation, material: materialIdentity } : undefined;
  return { product: productId, item: item.id, ...depth, ...(section && { section }), ...(roundColumn && { roundColumn }), ...(hollowColumn && { hollowColumn }), ...(materialAssignment && { materialAssignment }) };
}


/** 🧱 Stages a single reversible native change for independently owned beam dimensions. */
export function beamDimensionsDiff(target: ExtrusionDepth, length: IfcValue, width: IfcValue, height: IfcValue): IfcDiff {
  const section = target.section;
  if (!section) throw Error("beam.section-unavailable");
  const groups: { id: bigint; fields: [Dimension, IfcValue][] }[] = [
    { id: target.item, fields: [[target, length]] },
    { id: section.profile, fields: [[section.width, width], [section.height, height]] },
  ];
  const changes = groups.flatMap(({ id, fields }) => {
    const modified = [];
    for (const [field, value] of fields) {
      if (value.kind !== "real") throw Error("beam.section-dimension");
      const next = ifcNumber(value);
      if (!Number.isFinite(next) || next <= 0) throw Error("beam.section-dimension");
      if (next !== field.value) modified.push({ index: field.index, value });
    }
    return modified.length ? [{ id, diff: { args: { modified } } }] : [];
  });
  return { entities: { modified: changes } };
}

/** ⭕ Stage one reversible height and radius change for a private circular column. */
export function roundDimensionsDiff(target: ExtrusionDepth, height: IfcValue, radius: IfcValue): IfcDiff {
  const section=target.roundColumn;
  if(!section)throw Error("column.section-unrepresentable");
  const groups:{id:bigint;field:Dimension;value:IfcValue}[]=[
    {id:target.item,field:target,value:height},
    {id:section.profile,field:section.radius,value:radius},
  ];
  const modified=groups.flatMap(({id,field,value})=>{
    if(value.kind!=="real"||!Number.isFinite(ifcNumber(value))||ifcNumber(value)<=0)throw Error("column.section-unrepresentable");
    return ifcNumber(value)===field.value?[]:[{id,diff:{args:{modified:[{index:field.index,value}]}}}];
  });
  return {entities:{modified}};
}

/** 🧱 Checks the extracted, world-space rectangular column mesh before publication. */
export function validRectangularExtrusionPreview(mesh: { positions: readonly (readonly number[])[]; indices: readonly number[] } | null | undefined): boolean {
  if (!mesh || !mesh.indices.length || mesh.indices.length % 3 || mesh.indices.length > 4096) return false;
  const points = new Set<string>();
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const triangle: number[][] = [];
    for (let j = 0; j < 3; j++) {
      const index = mesh.indices[i + j];
      if (!Number.isSafeInteger(index) || index! < 0 || index! >= mesh.positions.length) return false;
      const point = mesh.positions[index!];
      if (!point || point.length !== 3 || !point.every(Number.isFinite)) return false;
      points.add(point.join(","));
      if (points.size > 8) return false;
      triangle.push([...point]);
    }
    const [a, b, c] = triangle;
    const u = b!.map((n, k) => n - a![k]!), v = c!.map((n, k) => n - a![k]!);
    const scale = Math.max(...u.map(Math.abs), ...v.map(Math.abs));
    if (!Number.isFinite(scale) || scale === 0) return false;
    const x = u.map(n => n / scale), y = v.map(n => n / scale);
    const cross = [x[1]! * y[2]! - x[2]! * y[1]!, x[2]! * y[0]! - x[0]! * y[2]!, x[0]! * y[1]! - x[1]! * y[0]!];
    if (!cross.every(Number.isFinite) || cross.every(n => n === 0)) return false;
  }
  return points.size === 8;
}

/** ⭕ Validate a bounded, finite nondegenerate round-column preview before publishing its height edit. */
export function validRoundColumnPreview(mesh: { positions: readonly (readonly number[])[]; indices: readonly number[] } | null | undefined): boolean {
  if (!mesh || mesh.indices.length < 36 || mesh.indices.length % 3 || mesh.indices.length > 20000) return false;
  const points = new Set<string>();
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const triangle: number[][] = [];
    for (let j = 0; j < 3; j++) {
      const index = mesh.indices[i + j];
      if (!Number.isSafeInteger(index) || index! < 0 || index! >= mesh.positions.length) return false;
      const point = mesh.positions[index!];
      if (!point || point.length !== 3 || !point.every(Number.isFinite)) return false;
      points.add(point.join(","));
      triangle.push([...point]);
    }
    const [a,b,c] = triangle;
    const u=b!.map((n,k)=>n-a![k]!),v=c!.map((n,k)=>n-a![k]!);
    const scale=Math.max(...u.map(Math.abs),...v.map(Math.abs));
    if (!Number.isFinite(scale) || scale === 0) return false;
    const x=u.map(n=>n/scale),y=v.map(n=>n/scale);
    const cross=[x[1]!*y[2]!-x[2]!*y[1]!,x[2]!*y[0]!-x[0]!*y[2]!,x[0]!*y[1]!-x[1]!*y[0]!];
    if (!cross.every(Number.isFinite) || cross.every(n=>n===0)) return false;
  }
  return points.size >= 12;
}
