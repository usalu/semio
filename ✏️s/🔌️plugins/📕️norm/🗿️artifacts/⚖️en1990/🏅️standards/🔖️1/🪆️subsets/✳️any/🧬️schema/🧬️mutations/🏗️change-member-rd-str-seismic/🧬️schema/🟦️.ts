/** 🏗️ `change-member-rd-str-seismic` wire twin: the leaf payload `ChangeMemberRdStrSeismic`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberRdStrSeismic {
  mutation: "changeMemberRdStrSeismic";
  id: string;
  newRdStrSeismic: number;
}

export const parseChangeMemberRdStrSeismic: NormWireReader<ChangeMemberRdStrSeismic> = normWireObject<ChangeMemberRdStrSeismic>({ mutation: normWireRequired(normWireLiteral("changeMemberRdStrSeismic")), id: normWireRequired(normWireString), newRdStrSeismic: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
