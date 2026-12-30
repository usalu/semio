/** 🧬️ `Din18599Artifact` wire twin: the artifact document across its state lanes, exactly as `./🦀️.rs` writes it. Follows `./🔣️.json`
 * and kept by hand; readers judge structure and the schema's limits.
 * @see ./🔣️.json */
import { parseAirTreatmentEvidence, type AirTreatmentEvidence, parseCoolingSystem, type CoolingSystem, parseDhwSystem, type DhwSystem, parseDin18599BuildingCategory, type Din18599BuildingCategory, parseDin18599Attachment, type Din18599Attachment, parseDin18599UseClass, type Din18599UseClass, parseDin18599CalculationMethod, type Din18599CalculationMethod, parseDin18599AutomationClass, type Din18599AutomationClass, parseDin18599ConstructionState, type Din18599ConstructionState, parseDin18599MonthlyClimate, type Din18599MonthlyClimate, parseEnvelopeElement, type EnvelopeElement, parseHeatingSystem, type HeatingSystem, parseLightingSystem, type LightingSystem, parseRenewables, type Renewables, parseStatedZero, type StatedZero, parseThermalBridgeCorrectionEvidence, type ThermalBridgeCorrectionEvidence, parseThermalZone, type ThermalZone, parseVentilationSystem, type VentilationSystem } from "./📸️snapshot/🟦️.ts";
import { normWireArray, normWireDefault, normWireNullable, normWireNumber, normWireObject, normWireOptional, type NormWireReader, normWireRequired, normWireString, normWireRef } from "@semio-tech/norm-js/registry/contract";

export interface Din18599Artifact {
  buildingCategory: Din18599BuildingCategory;
  attachment: Din18599Attachment;
  useClass: Din18599UseClass;
  method: Din18599CalculationMethod;
  netFloorAreaM2: number;
  heatedVolumeM3: number;
  gegQpFactor: number;
  deltaUWbWM2k: number;
  automationClass: Din18599AutomationClass;
  constructionState: Din18599ConstructionState;
  zones: ThermalZone[];
  elements: EnvelopeElement[];
  heating: HeatingSystem;
  dhw: DhwSystem;
  ventilation: VentilationSystem;
  cooling: CoolingSystem;
  lighting: LightingSystem;
  renewables: Renewables;
  climate: Din18599MonthlyClimate;
  climateTable: { childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; };
  thermalBridgeCorrection: ThermalBridgeCorrectionEvidence | null;
  airTreatmentEvidence: AirTreatmentEvidence | null;
  /** @state artifact */
  statedZeros?: StatedZero[];
}

export const parseDin18599Artifact: NormWireReader<Din18599Artifact> = normWireObject<Din18599Artifact>({ buildingCategory: normWireRequired(parseDin18599BuildingCategory), attachment: normWireRequired(parseDin18599Attachment), useClass: normWireRequired(parseDin18599UseClass), method: normWireRequired(parseDin18599CalculationMethod), netFloorAreaM2: normWireRequired(normWireNumber), heatedVolumeM3: normWireRequired(normWireNumber), gegQpFactor: normWireRequired(normWireNumber), deltaUWbWM2k: normWireRequired(normWireNumber), automationClass: normWireRequired(parseDin18599AutomationClass), constructionState: normWireRequired(parseDin18599ConstructionState), zones: normWireRequired(normWireArray(parseThermalZone)), elements: normWireRequired(normWireArray(parseEnvelopeElement)), heating: normWireRequired(normWireRef(() => parseHeatingSystem)), dhw: normWireRequired(normWireRef(() => parseDhwSystem)), ventilation: normWireRequired(normWireRef(() => parseVentilationSystem)), cooling: normWireRequired(normWireRef(() => parseCoolingSystem)), lighting: normWireRequired(normWireRef(() => parseLightingSystem)), renewables: normWireRequired(parseRenewables), climate: normWireRequired(normWireRef(() => parseDin18599MonthlyClimate)), climateTable: normWireRequired(normWireObject<{ childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; }>({ childId: normWireRequired(normWireString), target: normWireRequired(normWireObject<{ artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }>({ artifactId: normWireRequired(normWireString), dialect: normWireRequired(normWireObject<{ artifactKind: string; standard: string; subset: string; }>({ artifactKind: normWireRequired(normWireString), standard: normWireRequired(normWireString), subset: normWireRequired(normWireString) })) })) })), thermalBridgeCorrection: normWireRequired(normWireNullable(parseThermalBridgeCorrectionEvidence)), airTreatmentEvidence: normWireDefault(normWireNullable(parseAirTreatmentEvidence), () => null) , statedZeros: normWireOptional(normWireArray(parseStatedZero)) });
