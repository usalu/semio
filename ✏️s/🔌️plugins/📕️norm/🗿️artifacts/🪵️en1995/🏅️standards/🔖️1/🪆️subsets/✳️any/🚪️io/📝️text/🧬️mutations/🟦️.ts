/** 📝️ `En1995MutationsText` wire twin: the serialized text form this facet's grammar and codec speak, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { type NormJson, normWireJson, normWireMap, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export type En1995MutationsText = { [key: string]: NormJson };

export const parseEn1995MutationsText: NormWireReader<En1995MutationsText> = normWireMap(normWireJson);
