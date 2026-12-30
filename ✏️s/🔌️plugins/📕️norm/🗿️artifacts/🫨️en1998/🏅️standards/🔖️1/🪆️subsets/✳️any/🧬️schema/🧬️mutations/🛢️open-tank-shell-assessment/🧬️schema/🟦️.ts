/** 🛢️ `open-tank-shell-assessment` wire twin: the leaf payload `OpenTankShellAssessment`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireAll, normWireArray, normWireInteger, normWireJson, normWireLiteral, normWireNullable, normWireObject, normWireOptional, normWireRange, normWireRequired, type NormJson, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment } from "../../../📸️snapshot/🟦️.ts";

export interface OpenTankShellAssessment {
  mutation: "openTankShellAssessment";
  index?: number | null;
  assessment: En1998TankShellAssessment;
}

export const parseOpenTankShellAssessment: NormWireReader<OpenTankShellAssessment> = normWireObject<OpenTankShellAssessment>({ mutation: normWireRequired(normWireLiteral("openTankShellAssessment")), index: normWireOptional(normWireNullable(normWireRange(normWireInteger, {"minimum":0}))), assessment: normWireRequired(normWireAll(parseEn1998TankShellAssessment, normWireObject<{ sections?: NormJson[]; }>({ sections: normWireOptional(normWireArray(normWireJson, 0, 0)) }, false))) });
