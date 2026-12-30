/** 🗄️ `change-wall-ground` wire twin: the leaf payload `ChangeWallGround`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeWallGround {
  mutation: "changeWallGround";
  id: string;
  backfillSlopeDeg: number | null;
  backBatterDeg: number | null;
  baseFrictionDeg: number | null;
  backfillSaturatedGamma: number | null;
  weightArm: number | null;
}

export const parseChangeWallGround: NormWireReader<ChangeWallGround> = normWireObject<ChangeWallGround>({ mutation: normWireRequired(normWireLiteral("changeWallGround")), id: normWireRequired(normWireString), backfillSlopeDeg: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backBatterDeg: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":45}))), baseFrictionDeg: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backfillSaturatedGamma: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))), weightArm: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
