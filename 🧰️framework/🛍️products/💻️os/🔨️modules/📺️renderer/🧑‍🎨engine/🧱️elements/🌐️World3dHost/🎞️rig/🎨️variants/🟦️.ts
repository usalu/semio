/** 🎨️ The chosen material variant (`rig.variants`) laid over the mesh records: only their material changes, so geometry
 * and pictures stay as they are.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; pinned by `🧪️tests/🎨️variants`.
 */
import { type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { readRigLane } from "../🧬️lane/🟦️.ts";

const VARIED = new WeakMap<WorldMeshRecord, WeakMap<object, WorldMeshRecord>>();

/** 🖌️ The records as the variant `name` draws them; unlisted records, and every record without a known name, stay. */
export function worldMaterialVariant(records: readonly WorldMeshRecord[], rigJson: string | undefined, name: string | null | undefined): readonly WorldMeshRecord[] {
  if (typeof name !== "string") return records;
  const variant = readRigLane(rigJson).lane?.variants.find((item) => item.name === name);
  if (!variant) return records;
  return records.map((record) => {
    const material = variant.materials.get(record.id);
    if (!material) return record;
    let held = VARIED.get(record);
    if (!held) VARIED.set(record, (held = new WeakMap()));
    let varied = held.get(material);
    if (!varied) held.set(material, (varied = { ...record, material }));
    return varied;
  });
}
