/** 💥 `change-impact-action-height` wire twin: the leaf payload `ChangeImpactActionHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeImpactActionHeight {
  id: string;
  newHeight: number;
}

export const parseChangeImpactActionHeight: NormWireReader<ChangeImpactActionHeight> = normWireObject<ChangeImpactActionHeight>({ id: normWireRequired(normWireString), newHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
