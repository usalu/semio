/** 🔩️ `change-joint-preload-force` wire twin: the leaf payload `ChangeJointPreloadForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointPreloadForce {
  id: string;
  newPreloadForce: number;
}

export const parseChangeJointPreloadForce: NormWireReader<ChangeJointPreloadForce> = normWireObject<ChangeJointPreloadForce>({ id: normWireRequired(normWireString), newPreloadForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
