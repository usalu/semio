/** 💡️ `Din16798Inference` wire twin: the derived reading of the document, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface Din16798Inference {
  outline: Din16798Outline;
}

export interface Din16798Outline {
  sectionOutline: string[];
  fieldCount: number;
  entryCount: number;
}

export const parseDin16798Inference: NormWireReader<Din16798Inference> = normWireObject<Din16798Inference>({ outline: normWireRequired(normWireRef(() => parseDin16798Outline)) });
export const parseDin16798Outline: NormWireReader<Din16798Outline> = normWireObject<Din16798Outline>({ sectionOutline: normWireRequired(normWireArray(normWireString)), fieldCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), entryCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
