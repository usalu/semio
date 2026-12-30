/** 🏛️ `change-load-case-lengthwise` wire twin: the leaf payload `ChangeLoadCaseLengthwise`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeLoadCaseLengthwise {
  mutation: "changeLoadCaseLengthwise";
  footingId: string;
  id: string;
  horizontalPermanentLengthwise: number | null;
  momentPermanentLengthwise: number | null;
}

export const parseChangeLoadCaseLengthwise: NormWireReader<ChangeLoadCaseLengthwise> = normWireObject<ChangeLoadCaseLengthwise>({ mutation: normWireRequired(normWireLiteral("changeLoadCaseLengthwise")), footingId: normWireRequired(normWireString), id: normWireRequired(normWireString), horizontalPermanentLengthwise: normWireRequired(normWireNullable(normWireNumber)), momentPermanentLengthwise: normWireRequired(normWireNullable(normWireNumber)) });
