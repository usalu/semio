/** 🧱 `change-emb-wall-delta-active-deg` wire twin: the leaf payload `ChangeEmbWallDeltaActiveDeg`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallDeltaActiveDeg {
  mutation: "changeEmbWallDeltaActiveDeg";
  id: string;
  newDeltaActiveDeg: number;
}

export const parseChangeEmbWallDeltaActiveDeg: NormWireReader<ChangeEmbWallDeltaActiveDeg> = normWireObject<ChangeEmbWallDeltaActiveDeg>({ mutation: normWireRequired(normWireLiteral("changeEmbWallDeltaActiveDeg")), id: normWireRequired(normWireString), newDeltaActiveDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})) });
