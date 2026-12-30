import type { IfcEntity, IfcSnapshot, IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { captureIfcIoControl, ifcCheckpoint, type IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import { IfcGeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { entityValues } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/model-fields.ts";
import { inspectMaterials } from "./material-inspector-overlay.ts";

export type IfcMaterialRemovalInput = { product: bigint; relation: bigint; expectedMaterial: bigint };
/** 🧹 Remove an exclusively owned direct material association and retain the material. */
export async function removeMaterialAssignmentDiff(snapshot: IfcSnapshot, input: IfcMaterialRemovalInput, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (!input || [input.product, input.relation, input.expectedMaterial].some(id => typeof id !== "bigint" || id < 1n)) throw Error("material.input");
  const { product, relation, expectedMaterial } = input, control = captureIfcIoControl(source);
  const captured = await IfcGeometryGraph.capture(snapshot, control), graph = captured.artifact;
  if (!graph) throw Error("material.graph");
  const inspection = await inspectMaterials(graph.snapshot, product, control), match = inspection.reassignable;
  if (!match || match.relation !== relation || match.expectedMaterial !== expectedMaterial) throw Error("material.stale-or-ambiguous");
  const indexed = graph.indexed(relation);
  if (!indexed) throw Error("material.relation");
  const { header, entities } = graph.snapshot;
  function* values(): Generator<IfcValue> {
    for (const args of [header.fileDescription, header.fileName, header.fileSchema]) {
      yield* entityValues({ id: 0n, name: "", args });
    }
    for (const entity of entities) {
      if (entity.id !== relation) yield* entityValues(entity);
    }
  }
  let scanned = 0;
  for (const value of values()) {
    if (++scanned % control.batchSize! === 0) await ifcCheckpoint(control, "material-removal-references", scanned, 0);
    if (value.kind === "reference" && value.value === relation) throw Error("material.relation-inbound");
  }
  await ifcCheckpoint(control, "material-removal-complete", scanned, scanned);
  return { entities: { removed: [{ id: relation, index: indexed.ordinal }] } };
}
