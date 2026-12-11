/** 🏭️ `change-manufacturer-id` wire twin: the leaf payload `ChangeManufacturerId`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ChangeManufacturerId {
  newId: string;
}

export const parseChangeManufacturerId: NormWireReader<ChangeManufacturerId> = normWireObject<ChangeManufacturerId>({ newId: normWireRequired(normWireString) });
