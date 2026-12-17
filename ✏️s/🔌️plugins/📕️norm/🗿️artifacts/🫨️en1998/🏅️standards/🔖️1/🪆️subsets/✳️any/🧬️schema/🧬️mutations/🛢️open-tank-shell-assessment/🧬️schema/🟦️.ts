/** 🛢️ `open-tank-shell-assessment` wire twin: the leaf payload `OpenTankShellAssessment`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireJson, normWireLiteral, normWireMap, normWireNullable, normWireObject, normWireOptional, normWireRange, normWireRequired, type NormJson, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface OpenTankShellAssessment {
  mutation: "openTankShellAssessment";
  index?: number | null;
  assessment: { [key: string]: NormJson };
}

export const parseOpenTankShellAssessment: NormWireReader<OpenTankShellAssessment> = normWireObject<OpenTankShellAssessment>({ mutation: normWireRequired(normWireLiteral("openTankShellAssessment")), index: normWireOptional(normWireNullable(normWireRange(normWireInteger, {"minimum":0}))), assessment: normWireRequired(normWireMap(normWireJson)) });
