/** 🚦️ `change-script-limits` wire twin: the leaf payload `ChangeScriptLimits`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireObject, normWireRange, type NormWireReader, normWireRequired } from "@semio-tech/norm-js/registry/contract";

export interface ChangeScriptLimits {
  newMaxSteps: number;
  newMaxRecursion: number;
  newTimeoutMs: number;
}

export const parseChangeScriptLimits: NormWireReader<ChangeScriptLimits> = normWireObject<ChangeScriptLimits>({ newMaxSteps: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), newMaxRecursion: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), newTimeoutMs: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
