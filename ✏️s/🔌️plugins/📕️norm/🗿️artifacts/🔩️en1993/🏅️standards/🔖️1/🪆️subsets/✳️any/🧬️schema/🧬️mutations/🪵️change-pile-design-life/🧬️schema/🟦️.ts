/** 🪵️ `change-pile-design-life` wire twin: the leaf payload `ChangePileDesignLife`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileDesignLife {
  id: string;
  newDesignLife: number;
}

export const parseChangePileDesignLife: NormWireReader<ChangePileDesignLife> = normWireObject<ChangePileDesignLife>({ id: normWireRequired(normWireString), newDesignLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
