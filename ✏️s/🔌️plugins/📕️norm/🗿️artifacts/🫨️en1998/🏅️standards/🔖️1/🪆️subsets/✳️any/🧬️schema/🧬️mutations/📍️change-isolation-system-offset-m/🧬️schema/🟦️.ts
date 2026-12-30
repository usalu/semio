/** 📍️ `change-isolation-system-offset-m` wire twin: the leaf payload `ChangeIsolationSystemOffsetM`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeIsolationSystemOffsetM {
  mutation: "changeIsolationSystemOffsetM";
  id: string;
  newOffsetDisplacementM: number;
}

export const parseChangeIsolationSystemOffsetM: NormWireReader<ChangeIsolationSystemOffsetM> = normWireObject<ChangeIsolationSystemOffsetM>({ mutation: normWireRequired(normWireLiteral("changeIsolationSystemOffsetM")), id: normWireRequired(normWireString), newOffsetDisplacementM: normWireRequired(normWireNumber) });
