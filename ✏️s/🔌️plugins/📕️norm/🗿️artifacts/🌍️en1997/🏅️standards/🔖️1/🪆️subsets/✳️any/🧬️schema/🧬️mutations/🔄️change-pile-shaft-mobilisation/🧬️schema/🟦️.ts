/** 🔄️ `change-pile-shaft-mobilisation` wire twin: the leaf payload `ChangePileShaftMobilisation`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileShaftMobilisation {
  mutation: "changePileShaftMobilisation";
  id: string;
  shaftMobilisationSettlement: number | null;
}

export const parseChangePileShaftMobilisation: NormWireReader<ChangePileShaftMobilisation> = normWireObject<ChangePileShaftMobilisation>({ mutation: normWireRequired(normWireLiteral("changePileShaftMobilisation")), id: normWireRequired(normWireString), shaftMobilisationSettlement: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
