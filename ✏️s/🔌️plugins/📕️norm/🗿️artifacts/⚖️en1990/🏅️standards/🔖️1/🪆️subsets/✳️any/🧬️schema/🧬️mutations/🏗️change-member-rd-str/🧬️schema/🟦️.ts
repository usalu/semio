/** 🏗️ `change-member-rd-str` wire twin: the leaf payload `ChangeMemberRdStr`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberRdStr {
  mutation: "changeMemberRdStr";
  id: string;
  newRdStr: number;
}

export const parseChangeMemberRdStr: NormWireReader<ChangeMemberRdStr> = normWireObject<ChangeMemberRdStr>({ mutation: normWireRequired(normWireLiteral("changeMemberRdStr")), id: normWireRequired(normWireString), newRdStr: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
