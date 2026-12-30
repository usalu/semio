/** 🏛️ `change-pile-action-tension` wire twin: the leaf payload `ChangePileActionTension`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileActionTension {
  mutation: "changePileActionTension";
  pileId: string;
  id: string;
  newTension: number;
}

export const parseChangePileActionTension: NormWireReader<ChangePileActionTension> = normWireObject<ChangePileActionTension>({ mutation: normWireRequired(normWireLiteral("changePileActionTension")), pileId: normWireRequired(normWireString), id: normWireRequired(normWireString), newTension: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
