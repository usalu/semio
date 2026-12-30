/** 🕳 `remove-stated-zero` wire twin: the leaf payload `RemoveStatedZero`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RemoveStatedZero {
  mutation: "removeStatedZero";
  path: string;
}

export const parseRemoveStatedZero: NormWireReader<RemoveStatedZero> = normWireObject<RemoveStatedZero>({ mutation: normWireRequired(normWireLiteral("removeStatedZero")), path: normWireRequired(normWireString) });
