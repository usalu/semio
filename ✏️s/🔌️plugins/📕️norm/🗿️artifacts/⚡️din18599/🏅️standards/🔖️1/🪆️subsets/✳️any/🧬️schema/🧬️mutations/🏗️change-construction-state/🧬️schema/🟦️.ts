/** 🏗️ `change-construction-state` wire twin: the leaf payload `ChangeConstructionState`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, type NormWireReader, normWireRequired } from "@semio-tech/norm-js/registry/contract";
import { type Din18599ConstructionState, parseDin18599ConstructionState } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeConstructionState {
  mutation: "changeConstructionState";
  newConstructionState: Din18599ConstructionState;
}

export const parseChangeConstructionState: NormWireReader<ChangeConstructionState> = normWireObject<ChangeConstructionState>({ mutation: normWireRequired(normWireLiteral("changeConstructionState")), newConstructionState: normWireRequired(parseDin18599ConstructionState) });
