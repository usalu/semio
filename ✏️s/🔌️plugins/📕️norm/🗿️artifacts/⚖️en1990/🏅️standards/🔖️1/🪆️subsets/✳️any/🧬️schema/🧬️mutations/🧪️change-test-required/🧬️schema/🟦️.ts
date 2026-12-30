/** 🧪 `change-test-required` wire twin: the leaf payload `ChangeTestRequired`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTestRequired {
  mutation: "changeTestRequired";
  id: string;
  newRequired: number;
}

export const parseChangeTestRequired: NormWireReader<ChangeTestRequired> = normWireObject<ChangeTestRequired>({ mutation: normWireRequired(normWireLiteral("changeTestRequired")), id: normWireRequired(normWireString), newRequired: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
