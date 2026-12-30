/** 🧨 `change-internal-explosion-volume` wire twin: the leaf payload `ChangeInternalExplosionVolume`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeInternalExplosionVolume {
  id: string;
  newVolume: number;
}

export const parseChangeInternalExplosionVolume: NormWireReader<ChangeInternalExplosionVolume> = normWireObject<ChangeInternalExplosionVolume>({ id: normWireRequired(normWireString), newVolume: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
