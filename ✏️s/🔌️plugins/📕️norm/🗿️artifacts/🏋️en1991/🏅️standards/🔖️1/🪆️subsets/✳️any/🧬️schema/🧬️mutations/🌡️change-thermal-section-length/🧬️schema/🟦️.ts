/** 🌡 `change-thermal-section-length` wire twin: the leaf payload `ChangeThermalSectionLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeThermalSectionLength {
  id: string;
  newLength: number;
}

export const parseChangeThermalSectionLength: NormWireReader<ChangeThermalSectionLength> = normWireObject<ChangeThermalSectionLength>({ id: normWireRequired(normWireString), newLength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
