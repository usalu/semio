/** 🌀 `change-dynamic-element-height` wire twin: the leaf payload `ChangeDynamicElementHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeDynamicElementHeight {
  id: string;
  newHeight: number;
}

export const parseChangeDynamicElementHeight: NormWireReader<ChangeDynamicElementHeight> = normWireObject<ChangeDynamicElementHeight>({ id: normWireRequired(normWireString), newHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
