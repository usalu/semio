/** 🏗️ `change-member-rd-geo-accidental` wire twin: the leaf payload `ChangeMemberRdGeoAccidental`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberRdGeoAccidental {
  mutation: "changeMemberRdGeoAccidental";
  id: string;
  newRdGeoAccidental: number;
}

export const parseChangeMemberRdGeoAccidental: NormWireReader<ChangeMemberRdGeoAccidental> = normWireObject<ChangeMemberRdGeoAccidental>({ mutation: normWireRequired(normWireLiteral("changeMemberRdGeoAccidental")), id: normWireRequired(normWireString), newRdGeoAccidental: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
