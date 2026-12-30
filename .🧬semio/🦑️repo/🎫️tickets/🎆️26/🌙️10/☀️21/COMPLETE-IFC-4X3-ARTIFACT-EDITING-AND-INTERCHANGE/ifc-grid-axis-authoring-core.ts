import { IfcGeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { captureIfcGeometryControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/control.ts";
import { captureIfcIoControlScope, ifcCheckpoint, runIfcIoSteps, type IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import { ifc4x3Catalog, ifcAttributeDeclarations, type IfcTypeExpression } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import type { IfcSnapshot } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { Ifc4x3Mutation } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts";
import { declaredField } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/model-fields.ts";
import { checkIfcValueDomainSteps } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📚️catalog/⚖️domain/🟦️.ts";

export type GridAxisTag = {
  grid: bigint; axis: bigint; curve: bigint; direction: "U" | "V" | "W"; index: number;
  tag: string | undefined; domain: IfcTypeExpression; editable: boolean; optional: boolean;
};

const axisGroups = [["U","UAXES"],["V","VAXES"],["W","WAXES"]] as const;

/** 📐 Inspect authored axis tags under the selected native grid and its ownership roster. */
export async function inspectGridAxisTags(snapshot: IfcSnapshot, gridId: bigint, source: IfcIoControl): Promise<GridAxisTag[]> {
  const scope = captureIfcIoControlScope(captureIfcGeometryControl(source)), control = scope.control;
  return scope.run(async () => {
    const {artifact:graph} = await IfcGeometryGraph.capture(snapshot, control);
    const grid = graph?.lookup(gridId);
    if (!graph || grid?.name !== "IFCGRID" || grid.complex?.length) return [];
    const result:GridAxisTag[] = [];
    const seen = new Set<bigint>();
    let visited = 0;
    for (const [direction, name] of axisGroups) {
      const group = declaredField(grid,name).value;
      if (direction === "W" && group?.kind === "unset") continue;
      if (group?.kind !== "aggregate" || !group.value.length) return [];
      for (const ref of group.value) {
        if (visited++ % control.batchSize! === 0) await ifcCheckpoint(control,"grid-axis-roster",visited-1,0);
        if (ref.kind !== "reference" || seen.has(ref.value)) return [];
        const axis = graph.lookup(ref.value);
        if (axis?.name !== "IFCGRIDAXIS" || axis.complex?.length || axis.args.length !== 3) return [];
        const tag = declaredField(axis,"AXISTAG"), curve = declaredField(axis,"AXISCURVE").value;
        const sense = declaredField(axis,"SAMESENSE").value;
        if (!tag.domain || (tag.value?.kind !== "unset" && tag.value?.kind !== "string") ||
            curve?.kind !== "reference" || !graph.lookup(curve.value) ||
            sense?.kind !== "enum" || (sense.value !== "T" && sense.value !== "F")) return [];
        const owners = graph.gridOwnersFor(axis.id), owner = owners.next().value;
        const editable = owner?.grid.id === grid.id && owners.next().done === true;
        result.push({grid:grid.id, axis:axis.id, curve:curve.value, direction, index:tag.index, tag:tag.value.kind==="string"?tag.value.value:undefined, domain:tag.domain, editable, optional:ifcAttributeDeclarations(axis.name)?.[tag.index]?.optional===true});
        seen.add(axis.id);
      }
    }
    await ifcCheckpoint(control,"grid-axis-roster",visited,visited);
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
