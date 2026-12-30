/** 🧪 `change-test-std-dev` wire twin: the leaf payload `ChangeTestStdDev`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTestStdDev {
  mutation: "changeTestStdDev";
  id: string;
  newStdDev: number;
}

export const parseChangeTestStdDev: NormWireReader<ChangeTestStdDev> = normWireObject<ChangeTestStdDev>({ mutation: normWireRequired(normWireLiteral("changeTestStdDev")), id: normWireRequired(normWireString), newStdDev: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
