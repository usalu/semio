/** ➖ `remove-pile-action` wire twin: the leaf payload `RemovePileAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RemovePileAction {
  mutation: "removePileAction";
  pileId: string;
  index: number;
}

export const parseRemovePileAction: NormWireReader<RemovePileAction> = normWireObject<RemovePileAction>({ mutation: normWireRequired(normWireLiteral("removePileAction")), pileId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
