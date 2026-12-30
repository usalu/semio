/** 🌉️ `change-bridge-design-life` wire twin: the leaf payload `ChangeBridgeDesignLife`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeDesignLife {
  id: string;
  newDesignLife: number;
}

export const parseChangeBridgeDesignLife: NormWireReader<ChangeBridgeDesignLife> = normWireObject<ChangeBridgeDesignLife>({ id: normWireRequired(normWireString), newDesignLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
