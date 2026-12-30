/** 🗄️ `change-wall-rebar-friction` wire twin: the leaf payload `ChangeWallRebarFriction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeWallRebarFriction {
  mutation: "changeWallRebarFriction";
  id: string;
  newReinforcementFriction: number;
}

export const parseChangeWallRebarFriction: NormWireReader<ChangeWallRebarFriction> = normWireObject<ChangeWallRebarFriction>({ mutation: normWireRequired(normWireLiteral("changeWallRebarFriction")), id: normWireRequired(normWireString), newReinforcementFriction: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
