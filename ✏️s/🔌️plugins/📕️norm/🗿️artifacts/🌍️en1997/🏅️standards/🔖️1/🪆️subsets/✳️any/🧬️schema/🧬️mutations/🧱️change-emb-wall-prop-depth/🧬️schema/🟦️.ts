/** 🧱 `change-emb-wall-prop-depth` wire twin: the leaf payload `ChangeEmbWallPropDepth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallPropDepth {
  mutation: "changeEmbWallPropDepth";
  id: string;
  newPropDepth: number;
}

export const parseChangeEmbWallPropDepth: NormWireReader<ChangeEmbWallPropDepth> = normWireObject<ChangeEmbWallPropDepth>({ mutation: normWireRequired(normWireLiteral("changeEmbWallPropDepth")), id: normWireRequired(normWireString), newPropDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
