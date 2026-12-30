/** 🥶️ `change-cf-corner-radius` wire twin: the leaf payload `ChangeCfCornerRadius`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCfCornerRadius {
  id: string;
  newCornerRadius: number;
}

export const parseChangeCfCornerRadius: NormWireReader<ChangeCfCornerRadius> = normWireObject<ChangeCfCornerRadius>({ id: normWireRequired(normWireString), newCornerRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
