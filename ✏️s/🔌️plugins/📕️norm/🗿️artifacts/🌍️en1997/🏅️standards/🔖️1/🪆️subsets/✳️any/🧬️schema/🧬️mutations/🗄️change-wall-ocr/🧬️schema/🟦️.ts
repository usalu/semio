/** 🗄️ `change-wall-ocr` wire twin: the leaf payload `ChangeWallOcr`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeWallOcr {
  mutation: "changeWallOcr";
  id: string;
  newOcr: number;
}

export const parseChangeWallOcr: NormWireReader<ChangeWallOcr> = normWireObject<ChangeWallOcr>({ mutation: normWireRequired(normWireLiteral("changeWallOcr")), id: normWireRequired(normWireString), newOcr: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
