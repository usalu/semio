/** ✏️ `change-building-structural-model` wire twin: the leaf payload `ChangeBuildingStructuralModel`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBuildingStructuralModel {
  mutation: "changeBuildingStructuralModel";
  id: string;
  newStructuralModel: "planar" | "spatial" | "unstated";
}

export const parseChangeBuildingStructuralModel: NormWireReader<ChangeBuildingStructuralModel> = normWireObject<ChangeBuildingStructuralModel>({ mutation: normWireRequired(normWireLiteral("changeBuildingStructuralModel")), id: normWireRequired(normWireString), newStructuralModel: normWireRequired(normWireLiteral("planar", "spatial", "unstated")) });
