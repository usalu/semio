/** 🔓️ `remove-selection-constraint` wire twin: the leaf payload `RemoveSelectionConstraint`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireObject, normWireString, normWireRange, type NormWireReader, normWireRequired } from "@semio-tech/norm-js/registry/contract";

export interface RemoveSelectionConstraint {
  index: number;
  expectedId: string;
}

export const parseRemoveSelectionConstraint: NormWireReader<RemoveSelectionConstraint> = normWireObject<RemoveSelectionConstraint>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), expectedId: normWireRequired(normWireString) });
