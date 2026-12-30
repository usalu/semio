/** 🛢️ `change-silo-shell-shear-stress` wire twin: the leaf payload `ChangeSiloShellShearStress`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSiloShellShearStress {
  id: string;
  newShellShearStress: number;
}

export const parseChangeSiloShellShearStress: NormWireReader<ChangeSiloShellShearStress> = normWireObject<ChangeSiloShellShearStress>({ id: normWireRequired(normWireString), newShellShearStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
