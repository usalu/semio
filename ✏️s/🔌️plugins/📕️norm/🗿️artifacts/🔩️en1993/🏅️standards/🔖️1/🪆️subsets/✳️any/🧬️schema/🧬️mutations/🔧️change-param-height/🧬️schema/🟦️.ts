/** 🔧️ `change-param-height` wire twin: the leaf payload `ChangeParamHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeParamHeight {
  id: string;
  newHeight: number;
}

export const parseChangeParamHeight: NormWireReader<ChangeParamHeight> = normWireObject<ChangeParamHeight>({ id: normWireRequired(normWireString), newHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
