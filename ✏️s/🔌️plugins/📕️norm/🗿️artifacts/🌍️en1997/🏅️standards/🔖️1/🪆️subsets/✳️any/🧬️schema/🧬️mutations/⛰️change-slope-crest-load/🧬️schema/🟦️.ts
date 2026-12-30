/** ⛰️ `change-slope-crest-load` wire twin: the leaf payload `ChangeSlopeCrestLoad`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSlopeCrestLoad {
  mutation: "changeSlopeCrestLoad";
  id: string;
  crestLoad: number | null;
}

export const parseChangeSlopeCrestLoad: NormWireReader<ChangeSlopeCrestLoad> = normWireObject<ChangeSlopeCrestLoad>({ mutation: normWireRequired(normWireLiteral("changeSlopeCrestLoad")), id: normWireRequired(normWireString), crestLoad: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
