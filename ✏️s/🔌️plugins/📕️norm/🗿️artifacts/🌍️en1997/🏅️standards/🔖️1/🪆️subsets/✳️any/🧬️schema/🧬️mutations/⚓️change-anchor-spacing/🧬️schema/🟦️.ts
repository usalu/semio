/** ⚓️ `change-anchor-spacing` wire twin: the leaf payload `ChangeAnchorSpacing`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAnchorSpacing {
  mutation: "changeAnchorSpacing";
  id: string;
  spacing: number | null;
}

export const parseChangeAnchorSpacing: NormWireReader<ChangeAnchorSpacing> = normWireObject<ChangeAnchorSpacing>({ mutation: normWireRequired(normWireLiteral("changeAnchorSpacing")), id: normWireRequired(normWireString), spacing: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
