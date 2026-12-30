/** 🔥️ `change-fire-section-factor` wire twin: the leaf payload `ChangeFireSectionFactor`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFireSectionFactor {
  id: string;
  newSectionFactor: number;
}

export const parseChangeFireSectionFactor: NormWireReader<ChangeFireSectionFactor> = normWireObject<ChangeFireSectionFactor>({ id: normWireRequired(normWireString), newSectionFactor: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
