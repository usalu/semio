/** 🛢️ `record-tank-shell-basis` wire twin: the leaf payload `RecordTankShellBasis`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RecordTankShellBasis {
  mutation: "recordTankShellBasis";
  assessmentId: string;
  tankId: string;
  scope: string;
  heightM: number;
}

export const parseRecordTankShellBasis: NormWireReader<RecordTankShellBasis> = normWireObject<RecordTankShellBasis>({ mutation: normWireRequired(normWireLiteral("recordTankShellBasis")), assessmentId: normWireRequired(normWireString), tankId: normWireRequired(normWireString), scope: normWireRequired(normWireString), heightM: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
