/** 🏗️ `change-member-rd-str-accidental` wire twin: the leaf payload `ChangeMemberRdStrAccidental`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberRdStrAccidental {
  mutation: "changeMemberRdStrAccidental";
  id: string;
  newRdStrAccidental: number;
}

export const parseChangeMemberRdStrAccidental: NormWireReader<ChangeMemberRdStrAccidental> = normWireObject<ChangeMemberRdStrAccidental>({ mutation: normWireRequired(normWireLiteral("changeMemberRdStrAccidental")), id: normWireRequired(normWireString), newRdStrAccidental: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
