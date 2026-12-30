/** 🪵️ `change-pile-wall-thickness` wire twin: the leaf payload `ChangePileWallThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileWallThickness {
  id: string;
  newWallThickness: number;
}

export const parseChangePileWallThickness: NormWireReader<ChangePileWallThickness> = normWireObject<ChangePileWallThickness>({ id: normWireRequired(normWireString), newWallThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
