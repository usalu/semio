/** 🛢️ `record-tank-shell-roster-evidence` wire twin: the leaf payload `RecordTankShellRosterEvidence`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWirePattern, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RecordTankShellRosterEvidence {
  mutation: "recordTankShellRosterEvidence";
  assessmentId: string;
  source: string;
}

export const parseRecordTankShellRosterEvidence: NormWireReader<RecordTankShellRosterEvidence> = normWireObject<RecordTankShellRosterEvidence>({ mutation: normWireRequired(normWireLiteral("recordTankShellRosterEvidence")), assessmentId: normWireRequired(normWirePattern(normWireString, "\\S")), source: normWireRequired(normWireString) });
