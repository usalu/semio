/** ✏️ `change-building-ns-gamma-a` wire twin: the leaf payload `ChangeBuildingNsGammaA`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBuildingNsGammaA {
  mutation: "changeBuildingNsGammaA";
  id: string;
  newNonstructuralGammaA: number;
}

export const parseChangeBuildingNsGammaA: NormWireReader<ChangeBuildingNsGammaA> = normWireObject<ChangeBuildingNsGammaA>({ mutation: normWireRequired(normWireLiteral("changeBuildingNsGammaA")), id: normWireRequired(normWireString), newNonstructuralGammaA: normWireRequired(normWireNumber) });
