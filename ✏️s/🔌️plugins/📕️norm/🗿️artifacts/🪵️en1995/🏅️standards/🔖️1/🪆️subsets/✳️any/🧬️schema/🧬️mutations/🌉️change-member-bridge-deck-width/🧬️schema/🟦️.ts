/** 🌉️ `change-member-bridge-deck-width` wire twin: the leaf payload `ChangeMemberBridgeDeckWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberBridgeDeckWidth {
  memberId: string;
  newValue: number;
}

export const parseChangeMemberBridgeDeckWidth: NormWireReader<ChangeMemberBridgeDeckWidth> = normWireObject<ChangeMemberBridgeDeckWidth>({ memberId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
