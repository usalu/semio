/** 🧱️ `change-foundation-grout-thickness` wire twin: the leaf payload `ChangeFoundationGroutThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFoundationGroutThickness {
  id: string;
  newGroutThickness: number;
}

export const parseChangeFoundationGroutThickness: NormWireReader<ChangeFoundationGroutThickness> = normWireObject<ChangeFoundationGroutThickness>({ id: normWireRequired(normWireString), newGroutThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
