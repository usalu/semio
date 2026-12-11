/** 🌉️ Explicitly replace the extended thermal-bridge evidence. */
import { normWireLiteral, normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { parseThermalBridgeCorrectionEvidence, type ThermalBridgeCorrectionEvidence } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeThermalBridgeCorrection { mutation: "changeThermalBridgeCorrection"; newThermalBridgeCorrection: ThermalBridgeCorrectionEvidence | null; }
export const parseChangeThermalBridgeCorrection: NormWireReader<ChangeThermalBridgeCorrection> = normWireObject<ChangeThermalBridgeCorrection>({ mutation: normWireRequired(normWireLiteral("changeThermalBridgeCorrection")), newThermalBridgeCorrection: normWireRequired(normWireNullable(parseThermalBridgeCorrectionEvidence)) });
