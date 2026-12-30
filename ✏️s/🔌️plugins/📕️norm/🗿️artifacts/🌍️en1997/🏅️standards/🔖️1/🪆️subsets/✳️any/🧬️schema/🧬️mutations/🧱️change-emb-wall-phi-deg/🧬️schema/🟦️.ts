/** 🧱 `change-emb-wall-phi-deg` wire twin: the leaf payload `ChangeEmbWallPhiDeg`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallPhiDeg {
  mutation: "changeEmbWallPhiDeg";
  id: string;
  newPhiDeg: number;
}

export const parseChangeEmbWallPhiDeg: NormWireReader<ChangeEmbWallPhiDeg> = normWireObject<ChangeEmbWallPhiDeg>({ mutation: normWireRequired(normWireLiteral("changeEmbWallPhiDeg")), id: normWireRequired(normWireString), newPhiDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})) });
