/** 🥞️ `change-layer-cohesion-effective` wire twin: the leaf payload `ChangeLayerCohesionEffective`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeLayerCohesionEffective {
  mutation: "changeLayerCohesionEffective";
  id: string;
  newCohesionEffective: number;
}

export const parseChangeLayerCohesionEffective: NormWireReader<ChangeLayerCohesionEffective> = normWireObject<ChangeLayerCohesionEffective>({ mutation: normWireRequired(normWireLiteral("changeLayerCohesionEffective")), id: normWireRequired(normWireString), newCohesionEffective: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
