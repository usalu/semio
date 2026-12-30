/** 🕳️ `remove-stated-zero` wire twin: the leaf payload `RemoveStatedZero`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface RemoveStatedZero {
  path: string;
}

export const parseRemoveStatedZero: NormWireReader<RemoveStatedZero> = normWireObject<RemoveStatedZero>({ path: normWireRequired(normWireString) });
