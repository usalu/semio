/** 🧱 `change-emb-wall-thickness` wire twin: the leaf payload `ChangeEmbWallThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallThickness {
  mutation: "changeEmbWallThickness";
  id: string;
  newThickness: number;
}

export const parseChangeEmbWallThickness: NormWireReader<ChangeEmbWallThickness> = normWireObject<ChangeEmbWallThickness>({ mutation: normWireRequired(normWireLiteral("changeEmbWallThickness")), id: normWireRequired(normWireString), newThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
