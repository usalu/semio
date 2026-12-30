/** 🔺️ `Din18599Diff` wire twin: the sparse field delta a mutation raises, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireDefault, normWireInteger, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type HeatLedCogenerationEvidence, parseHeatLedCogenerationEvidence, type OccupancyProfile, parseOccupancyProfile, type FacadeDaylightEvidence, parseFacadeDaylightEvidence, type LightingRoomIndexEvidence, parseLightingRoomIndexEvidence, type WindProductionEvidence, parseWindProductionEvidence, type PvMonthlyEvidence, parsePvMonthlyEvidence, type FanOperatingSchedule, parseFanOperatingSchedule, type CoolingPlant, type Din18599Adjacency, type Din18599Attachment, type Din18599AutomationClass, type Din18599ConstructionState, type Din18599BuildingCategory, type Din18599CalculationMethod, type Din18599ElementKind, type Din18599UsageProfile, type Din18599UseClass, type EnvelopeElement, parseCoolingPlant, parseDin18599Adjacency, parseDin18599Attachment, parseDin18599AutomationClass, parseDin18599ConstructionState, parseDin18599BuildingCategory, parseDin18599CalculationMethod, parseDin18599ElementKind, parseDin18599UsageProfile, parseDin18599UseClass, parseEnvelopeElement, parseThermalMassClass, parseThermalZone, type ThermalMassClass, type ThermalZone } from "../📸️snapshot/🟦️.ts";

import { parseStatedZero, type StatedZero, parseAirTreatmentEvidence, type AirTreatmentEvidence, parseThermalBridgeCorrectionEvidence, type ThermalBridgeCorrectionEvidence } from "../📸️snapshot/🟦️.ts";

export interface Din18599Diff {
  /** @state artifact */
  buildingCategory: Din18599BuildingCategory | null;
  /** @state artifact */
  attachment: Din18599Attachment | null;
  /** @state artifact */
  useClass: Din18599UseClass | null;
  /** @state artifact */
  method: Din18599CalculationMethod | null;
  /** @state artifact */
  netFloorAreaM2: number | null;
  /** @state artifact */
  heatedVolumeM3: number | null;
  /** @state artifact */
  gegQpFactor: number | null;
  /** @state artifact */
  deltaUWbWM2k: number | null;
  thermalBridgeCorrection: ThermalBridgeCorrectionPatch | null;
  airTreatmentEvidence: AirTreatmentEvidencePatch | null;
  /** @state artifact */
  automationClass: Din18599AutomationClass | null;
  constructionState: Din18599ConstructionState | null;
  /** @state artifact */
  zones: Din18599ZonesRows | null;
  /** @state artifact */
  elements: Din18599ElementsRows | null;
  /** @state artifact */
  heating: Din18599HeatingPatch | null;
  /** @state artifact */
  dhw: Din18599DhwPatch | null;
  /** @state artifact */
  ventilation: Din18599VentilationPatch | null;
  /** @state artifact */
  cooling: Din18599CoolingPatch | null;
  /** @state artifact */
  lighting: Din18599LightingPatch | null;
  /** @state artifact */
  renewables: Din18599RenewablesPatch | null;
  /** @state artifact */
  climate: Din18599ClimatePatch | null;
  /** @state artifact */
  statedZeros?: StatedZerosRows;
}

export interface StatedZerosRows {
  stated: StatedZero[];
  withdrawn: string[];
}

export interface Din18599ClimatePatch {
  thetaEC: number[] | null;
  gHWM2: number[] | null;
}

export interface Din18599CoolingPatch {
  plant: Din18599CoolingPatchPlantValue | null;
}

export interface Din18599CoolingPatchPlantValue {
  value: CoolingPlant | null;
}

export interface Din18599DhwPatch {
  dwellingCount: number | null;
  specificDemandKwhPersonA: number | null;
  storageLossKwhA: number | null;
  distributionLossKwhA: number | null;
  energyCarrier: string | null;
}

export interface Din18599ElementsInserted {
  index: number;
  row: EnvelopeElement;
}

export interface Din18599ElementsModified {
  id: string;
  patch: Din18599ElementsPatch;
}

export interface Din18599ElementsMoved {
  id: string;
  from: number;
  to: number;
}

export interface Din18599ElementsPatch {
  labelEn: string | null;
  labelDe: string | null;
  kind: Din18599ElementKind | null;
  zoneId: string | null;
  areaM2: number | null;
  uValueWM2k: number | null;
  orientationDeg: number | null;
  tiltDeg: number | null;
  gValue: number | null;
  fc: number | null;
  transparentAreaRatio: Din18599ElementsPatchTransparentAreaRatioValue | null;
  adjacency: Din18599Adjacency | null;
}

export interface Din18599ElementsRemoved {
  id: string;
  index: number;
}

export interface Din18599ElementsRows {
  removed: Din18599ElementsRemoved[];
  inserted: Din18599ElementsInserted[];
  moved: Din18599ElementsMoved[];
  modified: Din18599ElementsModified[];
}

export interface Din18599HeatingPatch {
  generationEfficiency: number | null;
  distributionEfficiency: number | null;
  storageEfficiency: number | null;
  transferEfficiency: number | null;
  energyCarrier: string | null;
}

export interface Din18599LightingPatch {
  controlFactor: number | null;
}

export interface Din18599RenewablesPatch {
  pvMonthly: Din18599RenewablesPatchPvMonthlyValue | null;
  heatLedCogeneration: Din18599RenewablesPatchHeatLedCogenerationValue | null;
  windProduction: Din18599RenewablesPatchWindProductionValue | null;
  pvAreaM2: number | null;
  pvEfficiency: number | null;
  solarThermalKwhA: number | null;
}

export interface Din18599VentilationPatch {
  airflowM3H: number | null;
  heatRecoveryEta: number | null;
  fanPowerW: number | null;
}

export interface Din18599ZonesInserted {
  index: number;
  row: ThermalZone;
}

export interface Din18599ZonesModified {
  id: string;
  patch: Din18599ZonesPatch;
}

export interface Din18599ZonesMoved {
  id: string;
  from: number;
  to: number;
}

export interface Din18599ZonesPatch {
  labelEn: string | null;
  labelDe: string | null;
  usageProfile: Din18599UsageProfile | null;
  fanSchedule: Din18599ZonesPatchFanScheduleValue | null;
  occupancyProfile: Din18599ZonesPatchOccupancyProfileValue | null;
  facadeDaylight: Din18599ZonesPatchFacadeDaylightValue | null;
  lightingRoomIndex: Din18599ZonesPatchLightingRoomIndexValue | null;
  areaM2: number | null;
  volumeM3: number | null;
  thetaIHeatC: number | null;
  thetaICoolC: number | null;
  occupants: number | null;
  internalGainsWM2: number | null;
  lightingPowerWM2: number | null;
  thermalMassClass: ThermalMassClass | null;
  cWirkWhM2k: number | null;
}

export interface Din18599ZonesRemoved {
  id: string;
  index: number;
}

export interface Din18599ZonesRows {
  removed: Din18599ZonesRemoved[];
  inserted: Din18599ZonesInserted[];
  moved: Din18599ZonesMoved[];
  modified: Din18599ZonesModified[];
}

export interface ThermalBridgeCorrectionPatch {
  value: ThermalBridgeCorrectionEvidence | null;
}

export interface AirTreatmentEvidencePatch {
  value: AirTreatmentEvidence | null;
}

export interface Din18599ElementsPatchTransparentAreaRatioValue {
  value: number | null;
}

export interface Din18599RenewablesPatchPvMonthlyValue {
  value: PvMonthlyEvidence | null;
}

export interface Din18599RenewablesPatchHeatLedCogenerationValue {
  value: HeatLedCogenerationEvidence | null;
}

export interface Din18599RenewablesPatchWindProductionValue {
  value: WindProductionEvidence | null;
}

export interface Din18599ZonesPatchFanScheduleValue {
  value: FanOperatingSchedule | null;
}

export interface Din18599ZonesPatchOccupancyProfileValue {
  value: OccupancyProfile | null;
}

export interface Din18599ZonesPatchFacadeDaylightValue {
  value: FacadeDaylightEvidence | null;
}

export interface Din18599ZonesPatchLightingRoomIndexValue {
  value: LightingRoomIndexEvidence | null;
}

export const parseDin18599Diff: NormWireReader<Din18599Diff> = normWireObject<Din18599Diff>({ buildingCategory: normWireDefault(normWireNullable(parseDin18599BuildingCategory), () => null), attachment: normWireDefault(normWireNullable(parseDin18599Attachment), () => null), useClass: normWireDefault(normWireNullable(parseDin18599UseClass), () => null), method: normWireDefault(normWireNullable(parseDin18599CalculationMethod), () => null), netFloorAreaM2: normWireDefault(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0})), () => null), heatedVolumeM3: normWireDefault(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0})), () => null), gegQpFactor: normWireDefault(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0})), () => null), deltaUWbWM2k: normWireDefault(normWireNullable(normWireRange(normWireNumber, {"minimum":0})), () => null), thermalBridgeCorrection: normWireDefault(normWireNullable(normWireRef(() => parseThermalBridgeCorrectionPatch)), () => null), airTreatmentEvidence: normWireDefault(normWireNullable(normWireRef(() => parseAirTreatmentEvidencePatch)), () => null), automationClass: normWireDefault(normWireNullable(parseDin18599AutomationClass), () => null), constructionState: normWireDefault(normWireNullable(parseDin18599ConstructionState), () => null), zones: normWireDefault(normWireNullable(normWireRef(() => parseDin18599ZonesRows)), () => null), elements: normWireDefault(normWireNullable(normWireRef(() => parseDin18599ElementsRows)), () => null), heating: normWireDefault(normWireNullable(normWireRef(() => parseDin18599HeatingPatch)), () => null), dhw: normWireDefault(normWireNullable(normWireRef(() => parseDin18599DhwPatch)), () => null), ventilation: normWireDefault(normWireNullable(normWireRef(() => parseDin18599VentilationPatch)), () => null), cooling: normWireDefault(normWireNullable(normWireRef(() => parseDin18599CoolingPatch)), () => null), lighting: normWireDefault(normWireNullable(normWireRef(() => parseDin18599LightingPatch)), () => null), renewables: normWireDefault(normWireNullable(normWireRef(() => parseDin18599RenewablesPatch)), () => null), climate: normWireDefault(normWireNullable(normWireRef(() => parseDin18599ClimatePatch)), () => null) , statedZeros: normWireOptional(normWireRef(() => parseStatedZerosRows)) });
export const parseDin18599ClimatePatch: NormWireReader<Din18599ClimatePatch> = normWireObject<Din18599ClimatePatch>({ thetaEC: normWireRequired(normWireNullable(normWireArray(normWireRange(normWireNumber, {"minimum":-60,"maximum":60}), 12, 12))), gHWM2: normWireRequired(normWireNullable(normWireArray(normWireRange(normWireNumber, {"minimum":0,"maximum":600}), 12, 12))) });
export const parseDin18599CoolingPatch: NormWireReader<Din18599CoolingPatch> = normWireObject<Din18599CoolingPatch>({ plant: normWireRequired(normWireNullable(normWireRef(() => parseDin18599CoolingPatchPlantValue))) });
export const parseDin18599CoolingPatchPlantValue: NormWireReader<Din18599CoolingPatchPlantValue> = normWireObject<Din18599CoolingPatchPlantValue>({ value: normWireRequired(normWireNullable(parseCoolingPlant)) });
export const parseDin18599DhwPatch: NormWireReader<Din18599DhwPatch> = normWireObject<Din18599DhwPatch>({ dwellingCount: normWireRequired(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295}))), specificDemandKwhPersonA: normWireRequired(normWireNullable(normWireNumber)), storageLossKwhA: normWireRequired(normWireNullable(normWireNumber)), distributionLossKwhA: normWireRequired(normWireNullable(normWireNumber)), energyCarrier: normWireRequired(normWireNullable(normWireString)) });
export const parseDin18599ElementsInserted: NormWireReader<Din18599ElementsInserted> = normWireObject<Din18599ElementsInserted>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), row: normWireRequired(parseEnvelopeElement) });
export const parseDin18599ElementsModified: NormWireReader<Din18599ElementsModified> = normWireObject<Din18599ElementsModified>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseDin18599ElementsPatch)) });
export const parseDin18599ElementsMoved: NormWireReader<Din18599ElementsMoved> = normWireObject<Din18599ElementsMoved>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseDin18599ElementsPatch: NormWireReader<Din18599ElementsPatch> = normWireObject<Din18599ElementsPatch>({ labelEn: normWireRequired(normWireNullable(normWireString)), labelDe: normWireRequired(normWireNullable(normWireString)), kind: normWireRequired(normWireNullable(parseDin18599ElementKind)), zoneId: normWireRequired(normWireNullable(normWireString)), areaM2: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0,"maximum":100000}))), uValueWM2k: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), orientationDeg: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":360}))), tiltDeg: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":180}))), gValue: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1}))), fc: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1}))), transparentAreaRatio: normWireRequired(normWireNullable(normWireRef(() => parseDin18599ElementsPatchTransparentAreaRatioValue))), adjacency: normWireRequired(normWireNullable(parseDin18599Adjacency)) });
export const parseDin18599ElementsRemoved: NormWireReader<Din18599ElementsRemoved> = normWireObject<Din18599ElementsRemoved>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseDin18599ElementsRows: NormWireReader<Din18599ElementsRows> = normWireObject<Din18599ElementsRows>({ removed: normWireRequired(normWireArray(normWireRef(() => parseDin18599ElementsRemoved))), inserted: normWireRequired(normWireArray(normWireRef(() => parseDin18599ElementsInserted))), moved: normWireRequired(normWireArray(normWireRef(() => parseDin18599ElementsMoved))), modified: normWireRequired(normWireArray(normWireRef(() => parseDin18599ElementsModified))) });
export const parseDin18599HeatingPatch: NormWireReader<Din18599HeatingPatch> = normWireObject<Din18599HeatingPatch>({ generationEfficiency: normWireRequired(normWireNullable(normWireNumber)), distributionEfficiency: normWireRequired(normWireNullable(normWireNumber)), storageEfficiency: normWireRequired(normWireNullable(normWireNumber)), transferEfficiency: normWireRequired(normWireNullable(normWireNumber)), energyCarrier: normWireRequired(normWireNullable(normWireString)) });
export const parseDin18599LightingPatch: NormWireReader<Din18599LightingPatch> = normWireObject<Din18599LightingPatch>({ controlFactor: normWireRequired(normWireNullable(normWireNumber)) });
export const parseDin18599RenewablesPatch: NormWireReader<Din18599RenewablesPatch> = normWireObject<Din18599RenewablesPatch>({ pvMonthly: normWireRequired(normWireNullable(normWireRef(() => parseDin18599RenewablesPatchPvMonthlyValue))), heatLedCogeneration: normWireRequired(normWireNullable(normWireRef(() => parseDin18599RenewablesPatchHeatLedCogenerationValue))), windProduction: normWireRequired(normWireNullable(normWireRef(() => parseDin18599RenewablesPatchWindProductionValue))), pvAreaM2: normWireRequired(normWireNullable(normWireNumber)), pvEfficiency: normWireRequired(normWireNullable(normWireNumber)), solarThermalKwhA: normWireRequired(normWireNullable(normWireNumber)) });
export const parseDin18599VentilationPatch: NormWireReader<Din18599VentilationPatch> = normWireObject<Din18599VentilationPatch>({ airflowM3H: normWireRequired(normWireNullable(normWireNumber)), heatRecoveryEta: normWireRequired(normWireNullable(normWireNumber)), fanPowerW: normWireRequired(normWireNullable(normWireNumber)) });
export const parseDin18599ZonesInserted: NormWireReader<Din18599ZonesInserted> = normWireObject<Din18599ZonesInserted>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), row: normWireRequired(parseThermalZone) });
export const parseDin18599ZonesModified: NormWireReader<Din18599ZonesModified> = normWireObject<Din18599ZonesModified>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseDin18599ZonesPatch)) });
export const parseDin18599ZonesMoved: NormWireReader<Din18599ZonesMoved> = normWireObject<Din18599ZonesMoved>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseDin18599ZonesPatch: NormWireReader<Din18599ZonesPatch> = normWireObject<Din18599ZonesPatch>({ labelEn: normWireRequired(normWireNullable(normWireString)), labelDe: normWireRequired(normWireNullable(normWireString)), usageProfile: normWireRequired(normWireNullable(parseDin18599UsageProfile)), fanSchedule: normWireRequired(normWireNullable(normWireRef(() => parseDin18599ZonesPatchFanScheduleValue))), occupancyProfile: normWireRequired(normWireNullable(normWireRef(() => parseDin18599ZonesPatchOccupancyProfileValue))), facadeDaylight: normWireRequired(normWireNullable(normWireRef(() => parseDin18599ZonesPatchFacadeDaylightValue))), lightingRoomIndex: normWireRequired(normWireNullable(normWireRef(() => parseDin18599ZonesPatchLightingRoomIndexValue))), areaM2: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0,"maximum":1000000}))), volumeM3: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0,"maximum":10000000}))), thetaIHeatC: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":10,"maximum":30}))), thetaICoolC: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":18,"maximum":35}))), occupants: normWireRequired(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":10000}))), internalGainsWM2: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":100}))), lightingPowerWM2: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":100}))), thermalMassClass: normWireRequired(normWireNullable(parseThermalMassClass)), cWirkWhM2k: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1000}))) });
export const parseDin18599ZonesRemoved: NormWireReader<Din18599ZonesRemoved> = normWireObject<Din18599ZonesRemoved>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseDin18599ZonesRows: NormWireReader<Din18599ZonesRows> = normWireObject<Din18599ZonesRows>({ removed: normWireRequired(normWireArray(normWireRef(() => parseDin18599ZonesRemoved))), inserted: normWireRequired(normWireArray(normWireRef(() => parseDin18599ZonesInserted))), moved: normWireRequired(normWireArray(normWireRef(() => parseDin18599ZonesMoved))), modified: normWireRequired(normWireArray(normWireRef(() => parseDin18599ZonesModified))) });
export const parseThermalBridgeCorrectionPatch: NormWireReader<ThermalBridgeCorrectionPatch> = normWireObject<ThermalBridgeCorrectionPatch>({value: normWireRequired(normWireNullable(parseThermalBridgeCorrectionEvidence))});
export const parseAirTreatmentEvidencePatch: NormWireReader<AirTreatmentEvidencePatch> = normWireObject<AirTreatmentEvidencePatch>({ value: normWireRequired(normWireNullable(parseAirTreatmentEvidence)) });
export const parseDin18599ElementsPatchTransparentAreaRatioValue: NormWireReader<Din18599ElementsPatchTransparentAreaRatioValue> = normWireObject<Din18599ElementsPatchTransparentAreaRatioValue>({ value: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1}))) });
export const parseDin18599RenewablesPatchPvMonthlyValue: NormWireReader<Din18599RenewablesPatchPvMonthlyValue> = normWireObject<Din18599RenewablesPatchPvMonthlyValue>({ value: normWireRequired(normWireNullable(parsePvMonthlyEvidence)) });
export const parseDin18599RenewablesPatchHeatLedCogenerationValue: NormWireReader<Din18599RenewablesPatchHeatLedCogenerationValue> = normWireObject<Din18599RenewablesPatchHeatLedCogenerationValue>({ value: normWireRequired(normWireNullable(parseHeatLedCogenerationEvidence)) });
export const parseDin18599RenewablesPatchWindProductionValue: NormWireReader<Din18599RenewablesPatchWindProductionValue> = normWireObject<Din18599RenewablesPatchWindProductionValue>({ value: normWireRequired(normWireNullable(parseWindProductionEvidence)) });
export const parseDin18599ZonesPatchFanScheduleValue: NormWireReader<Din18599ZonesPatchFanScheduleValue> = normWireObject<Din18599ZonesPatchFanScheduleValue>({ value: normWireRequired(normWireNullable(parseFanOperatingSchedule)) });
export const parseDin18599ZonesPatchOccupancyProfileValue: NormWireReader<Din18599ZonesPatchOccupancyProfileValue> = normWireObject<Din18599ZonesPatchOccupancyProfileValue>({ value: normWireRequired(normWireNullable(parseOccupancyProfile)) });
export const parseDin18599ZonesPatchFacadeDaylightValue: NormWireReader<Din18599ZonesPatchFacadeDaylightValue> = normWireObject<Din18599ZonesPatchFacadeDaylightValue>({value:normWireRequired(normWireNullable(parseFacadeDaylightEvidence))});
export const parseDin18599ZonesPatchLightingRoomIndexValue: NormWireReader<Din18599ZonesPatchLightingRoomIndexValue> = normWireObject<Din18599ZonesPatchLightingRoomIndexValue>({value:normWireRequired(normWireNullable(parseLightingRoomIndexEvidence))});
export const parseStatedZerosRows: NormWireReader<StatedZerosRows> = normWireObject<StatedZerosRows>({ stated: normWireRequired(normWireArray(parseStatedZero)), withdrawn: normWireRequired(normWireArray(normWireString)) });
