/** 0️⃣ `change-stated-zero` wire twin: the leaf payload `ChangeStatedZero`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ChangeStatedZero {
  path: string;
  newReason: string;
}

export const parseChangeStatedZero: NormWireReader<ChangeStatedZero> = normWireObject<ChangeStatedZero>({ path: normWireRequired(normWireString), newReason: normWireRequired(normWireString) });
