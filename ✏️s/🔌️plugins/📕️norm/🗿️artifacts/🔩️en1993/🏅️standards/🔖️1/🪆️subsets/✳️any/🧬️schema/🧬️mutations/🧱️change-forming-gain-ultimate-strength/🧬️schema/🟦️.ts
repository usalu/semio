/** 🧱️ `change-forming-gain-ultimate-strength` wire twin: the leaf payload `ChangeFormingGainUltimateStrength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFormingGainUltimateStrength {
  id: string;
  newUltimateStrength: number;
}

export const parseChangeFormingGainUltimateStrength: NormWireReader<ChangeFormingGainUltimateStrength> = normWireObject<ChangeFormingGainUltimateStrength>({ id: normWireRequired(normWireString), newUltimateStrength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
