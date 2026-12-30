import { captureIfcExchangeGraph } from "../🚪️io/exchange-source.ts";
import { captureIfcGeometryControl } from "../🚪️io/geometry/control.ts";
import { captureIfcIoControlScope, ifcCheckpoint, runIfcIoSteps, type IfcIoControl } from "../🚪️io/control.ts";
import { ifc4x3Catalog, ifcAttributeDeclarations, type IfcTypeExpression } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { Ifc4x3Mutation } from "../🧬️schema/🧬️mutations/🟦️.ts";
import { declaredField } from "./model-fields.ts";
import { checkIfcValueDomainSteps } from "../../../../../📚️catalog/⚖️domain/🟦️.ts";

export type GridAxisTag = {
  grid: bigint; axis: bigint; curve: bigint; direction: "U" | "V" | "W"; index: number;
  tag: string | undefined; domain: IfcTypeExpression; editable: boolean; optional: boolean;
};

const axisGroups = [["U","UAXES"],["V","VAXES"],["W","WAXES"]] as const;

/** 📐 Inspect authored axis tags under the selected native grid and its ownership roster. */
export async function inspectGridAxisTags(snapshot: IfcSnapshot, gridId: bigint, source: IfcIoControl): Promise<GridAxisTag[]> {
  const scope = captureIfcIoControlScope(captureIfcGeometryControl(source)), control = scope.control;
  return scope.run(async () => {
    const {artifact} = await captureIfcExchangeGraph(snapshot, control);
    if (!artifact) return [];
    const entities = artifact.entities, batch = control.batchSize!;
    let grid: IfcEntity | undefined;
    for (let i = 0; i < entities.length; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-find", i, entities.length);
      if (entities[i]!.id === gridId) { grid = entities[i]; break; }
    }
    if (grid?.name !== "IFCGRID" || grid.complex?.length) return [];
    const requested: {id: bigint; direction: "U" | "V" | "W"}[] = [], seen = new Set<bigint>();
    let visited = 0;
    for (const [direction, name] of axisGroups) {
      const group = declaredField(grid,name).value;
      if (direction === "W" && group?.kind === "unset") continue;
      if (group?.kind !== "aggregate" || !group.value.length) return [];
      for (const ref of group.value) {
        if (visited++ % batch === 0) await ifcCheckpoint(control, "grid-axis-roster", visited-1, 0);
        if (ref.kind !== "reference" || seen.has(ref.value)) return [];
        requested.push({id:ref.value,direction}); seen.add(ref.value);
      }
    }
    const axes = new Map<bigint,IfcEntity>(), owners = new Map<bigint,{grid:bigint;count:number}>();
    for (let i = 0; i < entities.length; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-owners", i, entities.length);
      const entity = entities[i]!;
      if (seen.has(entity.id)) axes.set(entity.id,entity);
      if (entity.name !== "IFCGRID") continue;
      for (let group = 0; group < 3; group++) {
        const roster = entity.args[7 + group];
        if (roster?.kind !== "aggregate") continue;
        for (let n = 0; n < roster.value.length; n++) {
          if (n % batch === 0) await ifcCheckpoint(control, "index-grid-axes", n, roster.value.length);
          const ref = roster.value[n];
          if (ref?.kind !== "reference" || !seen.has(ref.value)) continue;
          const owner = owners.get(ref.value);
          if (owner) owner.count++; else owners.set(ref.value,{grid:entity.id,count:1});
        }
      }
    }
    const result:GridAxisTag[] = [], curves = new Set<bigint>();
    for (const item of requested) {
      if (result.length % batch === 0) await ifcCheckpoint(control, "grid-axis-roster", result.length, requested.length);
      const axis = axes.get(item.id);
      if (axis?.name !== "IFCGRIDAXIS" || axis.complex?.length || axis.args.length !== 3) return [];
      const tag = declaredField(axis,"AXISTAG"), curve = declaredField(axis,"AXISCURVE").value;
      const sense = declaredField(axis,"SAMESENSE").value;
      if (!tag.domain || (tag.value?.kind !== "unset" && tag.value?.kind !== "string") ||
          curve?.kind !== "reference" || sense?.kind !== "enum" || (sense.value !== "T" && sense.value !== "F")) return [];
      const owner = owners.get(axis.id), editable = owner?.grid === grid.id && owner.count === 1;
      curves.add(curve.value);
      result.push({grid:grid.id, axis:axis.id, curve:curve.value, direction:item.direction, index:tag.index, tag:tag.value.kind==="string"?tag.value.value:undefined, domain:tag.domain, editable, optional:ifcAttributeDeclarations(axis.name)?.[tag.index]?.optional===true});
    }
    for (let i = 0; i < entities.length && curves.size; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-curves", i, entities.length);
      curves.delete(entities[i]!.id);
    }
    if (curves.size) return [];
    await ifcCheckpoint(control, "grid-axis-roster", visited, visited);
    return result;
  });
}

/** 📝 Produce an exact native tag mutation after verifying the current grid and axis. */
export async function prepareGridAxisTag(snapshot: IfcSnapshot, expected: GridAxisTag, value: string | undefined, control: IfcIoControl): Promise<Ifc4x3Mutation | undefined> {
  const axes = await inspectGridAxisTags(snapshot, expected.grid, control);
  const target = axes.find(axis=>axis.axis===expected.axis);
  if (!target?.editable || !expected.editable || target.curve !== expected.curve || target.index !== expected.index ||
      target.direction !== expected.direction || target.tag !== expected.tag) throw Error("grid.axisStale");
  if (value === target.tag) return;
  if (value !== undefined && /\p{Cc}/u.test(value)) throw Error("grid.axisTagInvalid");
  const tag = value === undefined ? {kind:"unset" as const} : {kind:"string" as const,value};
  if (tag.kind === "string") {
    try { await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,target.domain,tag),control,"validate-grid-axis-tag"); }
    catch (error) {
      control.signal?.throwIfAborted();
      throw Error("grid.axisTagInvalid",{cause:error});
    }
  }
  else if (!target.optional) throw Error("grid.axisTagInvalid");
  control.signal?.throwIfAborted();
  return {mutation:"setEntityValue", id:target.axis, index:target.index, path:[], value:tag};
}
