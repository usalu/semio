/** 🏗️ `change-member-length` wire twin: the leaf payload `ChangeMemberLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberLength {
  mutation: "changeMemberLength";
  memberId: string;
  newLength: number;
}

export const parseChangeMemberLength: NormWireReader<ChangeMemberLength> = normWireObject<ChangeMemberLength>({ mutation: normWireRequired(normWireLiteral("changeMemberLength")), memberId: normWireRequired(normWireString), newLength: normWireRequired(normWireRange(normWireNumber, {"maximum":10000,"exclusiveMinimum":0})) });
