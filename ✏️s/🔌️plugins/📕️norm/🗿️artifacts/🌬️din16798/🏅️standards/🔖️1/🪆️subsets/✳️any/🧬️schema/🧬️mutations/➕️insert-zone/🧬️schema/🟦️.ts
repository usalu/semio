/** ➕️ `insert-zone` wire twin: the leaf payload `InsertZone`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireDefault, normWireInteger, normWireNullable, normWireObject, normWireRange, type NormWireReader, normWireRequired } from "@semio-tech/norm-js/registry/contract";
import { type Din16798ZoneDocument, parseDin16798ZoneDocument } from "../../../📸️snapshot/🟦️.ts";

export interface InsertZone {
  index: number | null;
  zone: Din16798ZoneDocument;
}

export const parseInsertZone: NormWireReader<InsertZone> = normWireObject<InsertZone>({ index: normWireDefault(normWireNullable(normWireRange(normWireInteger, {"minimum":0})), () => null), zone: normWireRequired(parseDin16798ZoneDocument) });
