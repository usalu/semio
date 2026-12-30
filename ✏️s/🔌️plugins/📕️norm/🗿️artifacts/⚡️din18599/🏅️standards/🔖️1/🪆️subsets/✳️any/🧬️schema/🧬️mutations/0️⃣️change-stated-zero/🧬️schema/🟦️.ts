/** 0️⃣ `change-stated-zero` wire twin: the leaf payload `ChangeStatedZero`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ChangeStatedZero {
  mutation: "changeStatedZero";
  path: string;
  newReason: string;
}

export const parseChangeStatedZero: NormWireReader<ChangeStatedZero> = normWireObject<ChangeStatedZero>({ mutation: normWireRequired(normWireLiteral("changeStatedZero")), path: normWireRequired(normWireString), newReason: normWireRequired(normWireString) });
