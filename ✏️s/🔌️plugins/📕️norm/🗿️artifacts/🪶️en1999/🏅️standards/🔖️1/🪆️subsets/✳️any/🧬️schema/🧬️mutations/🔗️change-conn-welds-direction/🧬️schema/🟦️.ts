/** 🔗️ `change-conn-welds-direction` wire twin: the leaf payload `ChangeConnWeldsDirection`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type WeldDirection, parseWeldDirection } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeConnWeldsDirection {
  mutation: "changeConnWeldsDirection";
  connectionId: string;
  newWeldsDirection: WeldDirection;
}

export const parseChangeConnWeldsDirection: NormWireReader<ChangeConnWeldsDirection> = normWireObject<ChangeConnWeldsDirection>({ mutation: normWireRequired(normWireLiteral("changeConnWeldsDirection")), connectionId: normWireRequired(normWireString), newWeldsDirection: normWireRequired(parseWeldDirection) });
