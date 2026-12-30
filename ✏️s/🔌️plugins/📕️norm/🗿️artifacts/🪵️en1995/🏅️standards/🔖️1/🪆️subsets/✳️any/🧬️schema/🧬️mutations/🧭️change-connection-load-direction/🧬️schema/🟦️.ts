/** 🧭️ `change-connection-load-direction` wire twin: the leaf payload `ChangeConnectionLoadDirection`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type LoadDirection, parseLoadDirection } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeConnectionLoadDirection {
  connectionId: string;
  newValue: LoadDirection;
}

export const parseChangeConnectionLoadDirection: NormWireReader<ChangeConnectionLoadDirection> = normWireObject<ChangeConnectionLoadDirection>({ connectionId: normWireRequired(normWireString), newValue: normWireRequired(parseLoadDirection) });
