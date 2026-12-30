/** 🏢️ `change-storey-bracing-load` wire twin: the leaf payload `ChangeStoreyBracingLoad`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeStoreyBracingLoad {
  id: string;
  newBracingLoad: number;
}

export const parseChangeStoreyBracingLoad: NormWireReader<ChangeStoreyBracingLoad> = normWireObject<ChangeStoreyBracingLoad>({ id: normWireRequired(normWireString), newBracingLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
