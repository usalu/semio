/** 🛢️ `change-silo-plan-area` wire twin: the leaf payload `ChangeSiloPlanArea`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSiloPlanArea {
  id: string;
  newPlanArea: number;
}

export const parseChangeSiloPlanArea: NormWireReader<ChangeSiloPlanArea> = normWireObject<ChangeSiloPlanArea>({ id: normWireRequired(normWireString), newPlanArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
