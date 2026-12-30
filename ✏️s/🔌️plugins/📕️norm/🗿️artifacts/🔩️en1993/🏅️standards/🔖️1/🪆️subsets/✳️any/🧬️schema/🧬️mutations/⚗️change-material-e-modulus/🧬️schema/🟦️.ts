/** ⚗️ `change-material-e-modulus` wire twin: the leaf payload `ChangeMaterialEModulus`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMaterialEModulus {
  id: string;
  newEModulus: number;
}

export const parseChangeMaterialEModulus: NormWireReader<ChangeMaterialEModulus> = normWireObject<ChangeMaterialEModulus>({ id: normWireRequired(normWireString), newEModulus: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
