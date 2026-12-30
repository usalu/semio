/** 🏗️ `change-pile-group-spacing` wire twin: the leaf payload `ChangePileGroupSpacing`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileGroupSpacing {
  mutation: "changePileGroupSpacing";
  id: string;
  newSpacing: number;
}

export const parseChangePileGroupSpacing: NormWireReader<ChangePileGroupSpacing> = normWireObject<ChangePileGroupSpacing>({ mutation: normWireRequired(normWireLiteral("changePileGroupSpacing")), id: normWireRequired(normWireString), newSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
