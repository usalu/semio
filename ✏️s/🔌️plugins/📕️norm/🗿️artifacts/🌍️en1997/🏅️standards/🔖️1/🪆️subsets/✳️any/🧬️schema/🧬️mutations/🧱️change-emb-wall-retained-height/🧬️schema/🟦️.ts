/** 🧱 `change-emb-wall-retained-height` wire twin: the leaf payload `ChangeEmbWallRetainedHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallRetainedHeight {
  mutation: "changeEmbWallRetainedHeight";
  id: string;
  newRetainedHeight: number;
}

export const parseChangeEmbWallRetainedHeight: NormWireReader<ChangeEmbWallRetainedHeight> = normWireObject<ChangeEmbWallRetainedHeight>({ mutation: normWireRequired(normWireLiteral("changeEmbWallRetainedHeight")), id: normWireRequired(normWireString), newRetainedHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
