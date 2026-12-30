/** 🚆 `change-derailment-design-force-y` wire twin: the leaf payload `ChangeDerailmentDesignForceY`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeDerailmentDesignForceY {
  id: string;
  newDesignForceY: number;
}

export const parseChangeDerailmentDesignForceY: NormWireReader<ChangeDerailmentDesignForceY> = normWireObject<ChangeDerailmentDesignForceY>({ id: normWireRequired(normWireString), newDesignForceY: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
