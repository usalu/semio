/** 🏗️ `change-pile-group-single-res` wire twin: the leaf payload `ChangePileGroupSingleRes`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileGroupSingleRes {
  mutation: "changePileGroupSingleRes";
  id: string;
  newSingleResistance: number;
}

export const parseChangePileGroupSingleRes: NormWireReader<ChangePileGroupSingleRes> = normWireObject<ChangePileGroupSingleRes>({ mutation: normWireRequired(normWireLiteral("changePileGroupSingleRes")), id: normWireRequired(normWireString), newSingleResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
