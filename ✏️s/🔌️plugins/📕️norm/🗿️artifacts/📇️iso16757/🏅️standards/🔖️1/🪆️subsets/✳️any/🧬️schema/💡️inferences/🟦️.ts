/** 💡️ `Iso16757Inference` wire twin: the derived reading of the document, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface Iso16757Inference {
  outline: Iso16757Outline;
}

export interface Iso16757Outline {
  sectionOutline: string[];
  fieldCount: number;
  entryCount: number;
}

export const parseIso16757Inference: NormWireReader<Iso16757Inference> = normWireObject<Iso16757Inference>({ outline: normWireRequired(normWireRef(() => parseIso16757Outline)) });
export const parseIso16757Outline: NormWireReader<Iso16757Outline> = normWireObject<Iso16757Outline>({ sectionOutline: normWireRequired(normWireArray(normWireString)), fieldCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), entryCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
