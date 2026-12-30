/** 💡️ `Din18599Inference` wire twin: the derived reading of the document, exactly as `./🦀️.rs` writes it. Follows `./🔣️.json`
 * and kept by hand; readers judge structure and the schema's limits.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface Din18599Inference {
  outline: Din18599Outline;
}

export interface Din18599Outline {
  sectionOutline: string[];
  fieldCount: number;
  entryCount: number;
}

export const parseDin18599Inference: NormWireReader<Din18599Inference> = normWireObject<Din18599Inference>({ outline: normWireRequired(normWireRef(() => parseDin18599Outline)) });
export const parseDin18599Outline: NormWireReader<Din18599Outline> = normWireObject<Din18599Outline>({ sectionOutline: normWireRequired(normWireArray(normWireString)), fieldCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), entryCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
