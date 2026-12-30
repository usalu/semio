/** 🔺️ `Din16798Diff` wire twin: the sparse field delta a mutation raises, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireAny, normWireArray, normWireBoolean, normWireDefault, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798SiteWindEvidence, parseDin16798SiteWindEvidence, type Din16798SteadyPressureEvidence, parseDin16798SteadyPressureEvidence, type Din16798EnvelopePressureTestEvidence, parseDin16798EnvelopePressureTestEvidence, type Din16798MonthlyFanEvidence, parseDin16798MonthlyFanEvidence, type Din16798VentilationInspectionEvidence, parseDin16798VentilationInspectionEvidence, type Din16798LocalThermalComfortEvidence, type Din16798HourlyComfortEvidence, type Din16798UnoccupiedVentilation, type Din16798VentSystemDocument, type Din16798ZoneDocument, type Din16798MechanicalCooling, parseDin16798MechanicalCooling, parseDin16798LocalThermalComfortEvidence, parseDin16798HourlyComfortEvidence, parseDin16798UnoccupiedVentilation, parseDin16798VentSystemDocument, parseDin16798ZoneDocument } from "../📸️snapshot/🟦️.ts";

export interface Din16798Diff {
  /** @state artifact */
  annex: ("En" | "De") | null;
  /** @state artifact */
  thetaRmC: number | null;
  /** @state artifact */
  outdoorCo2Ppm: number | null;
  /** @state artifact */
  envelopeN50HInv: number | null;
  /** @state artifact */
  envelopeVolumeM3: number | null;
  /** @state artifact */
  cellarAreaM2: number | null;
  /** @state artifact */
  cellarVentilationM3H: number | null;
  /** @state artifact */
  nightSetbackK: number | null;
  envelopePressureTest: Din16798EnvelopePressureTestEvidence | null;
  clearEnvelopePressureTest: boolean | null;
  siteWind: Din16798SiteWindEvidence | null;
  clearSiteWind: boolean | null;
  steadyPressure: Din16798SteadyPressureEvidence | null;
  clearSteadyPressure: boolean | null;
  /** @state artifact */
  zones: Din16798ZoneDelta;
  /** @state artifact */
  ventSystems: Din16798VentSystemDelta;
}

export interface Din16798ZoneDelta {
  removed: Din16798ZoneRemoval[];
  inserted: Din16798ZoneInsertion[];
  moved: Din16798ZoneRelocation[];
  modified: Din16798ZoneModification[];
}

export interface Din16798ZoneRemoval {
  id: string;
  index: number;
}

export interface Din16798ZoneInsertion {
  index: number;
  row: Din16798ZoneDocument;
}

export interface Din16798ZoneRelocation {
  id: string;
  from: number;
  to: number;
}

export interface Din16798ZoneModification {
  id: string;
  patch: Din16798ZonePatch;
}

export interface Din16798ZonePatch {
  name: string | null;
  usageType: string | null;
  floorAreaM2: number | null;
  occupants: number | null;
  comfortCategory: string | null;
  pollutionClass: string | null;
  comfortModel: string | null;
  tOpWinterC: number | null;
  tOpSummerC: number | null;
  airSpeedMS: number | null;
  clothingClo: number | null;
  metabolicRateMet: number | null;
  rhPercent: number | null;
  outdoorAirSuppliedM3H: number | null;
  co2Ppm: number | null;
  illuminanceLx: number | null;
  noiseDb: number | null;
  turbulenceIntensityPercent: number | null;
  ventMethod: string | null;
  ventSystemId: string | null;
  mechanicalCooling: Din16798MechanicalCooling | null;
  unoccupiedVentilation: Din16798UnoccupiedVentilation | null;
  clearUnoccupiedVentilation: boolean | null;
  hourlyComfort: Din16798HourlyComfortEvidence | null;
  clearHourlyComfort: boolean | null;
  localThermalComfort: Din16798LocalThermalComfortEvidence | null;
  clearLocalThermalComfort: boolean | null;
  ventilationEffectiveness: number | null;
  clearVentilationEffectiveness: boolean | null;
  ventilationEffectivenessReference: string | null;
  clearVentilationEffectivenessReference: boolean | null;
  localAirTemperatureC: number | null;
  clearLocalAirTemperatureC: boolean | null;
}

export interface Din16798VentSystemDelta {
  removed: Din16798VentSystemRemoval[];
  inserted: Din16798VentSystemInsertion[];
  moved: Din16798VentSystemRelocation[];
  modified: Din16798VentSystemModification[];
}

export interface Din16798VentSystemRemoval {
  id: string;
  index: number;
}

export interface Din16798VentSystemInsertion {
  index: number;
  row: Din16798VentSystemDocument;
}

export interface Din16798VentSystemRelocation {
  id: string;
  from: number;
  to: number;
}

export interface Din16798VentSystemModification {
  id: string;
  patch: Din16798VentSystemPatch;
}

export interface Din16798VentSystemPatch {
  name: string | null;
  systemType: string | null;
  sfpWM3S: number | null;
  sfpRequiredClass: number | null;
  heatRecoveryEta: number | null;
  odaClass: string | null;
  filterSupClass: string | null;
  yearsSinceInspection: number | null;
  humidificationRequiredKgH: number | null;
  humidificationProvidedKgH: number | null;
  fanQVM3S: number | null;
  fanTRunH: number | null;
  ductClass: string | null;
  ductTestPressurePa: number | null;
  ductLeakageM3SM2: number | null;
  designAirflowM3H: number | null;
  inspectionEvidence: Din16798VentilationInspectionEvidence | null;
  clearInspectionEvidence: boolean | null;
  monthlyFanEvidence: Din16798MonthlyFanEvidence | null;
  clearMonthlyFanEvidence: boolean | null;
}

export const parseDin16798Diff: NormWireReader<Din16798Diff> = normWireObject<Din16798Diff>({ annex: normWireDefault(normWireNullable(normWireLiteral("En", "De")), () => null), thetaRmC: normWireDefault(normWireNullable(normWireNumber), () => null), outdoorCo2Ppm: normWireDefault(normWireNullable(normWireNumber), () => null), envelopeN50HInv: normWireDefault(normWireNullable(normWireNumber), () => null), envelopeVolumeM3: normWireDefault(normWireNullable(normWireNumber), () => null), cellarAreaM2: normWireDefault(normWireNullable(normWireNumber), () => null), cellarVentilationM3H: normWireDefault(normWireNullable(normWireNumber), () => null), nightSetbackK: normWireDefault(normWireNullable(normWireNumber), () => null), envelopePressureTest: normWireDefault(normWireNullable(normWireRef(() => parseDin16798EnvelopePressureTestEvidence)), () => null), clearEnvelopePressureTest: normWireDefault(normWireNullable(normWireBoolean), () => null), siteWind: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SiteWindEvidence)), () => null), clearSiteWind: normWireDefault(normWireNullable(normWireBoolean), () => null), steadyPressure: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SteadyPressureEvidence)), () => null), clearSteadyPressure: normWireDefault(normWireNullable(normWireBoolean), () => null), zones: normWireRequired(normWireAny<[Din16798ZoneDelta]>(normWireRef(() => parseDin16798ZoneDelta))), ventSystems: normWireRequired(normWireAny<[Din16798VentSystemDelta]>(normWireRef(() => parseDin16798VentSystemDelta))) });
export const parseDin16798ZoneDelta: NormWireReader<Din16798ZoneDelta> = normWireObject<Din16798ZoneDelta>({ removed: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneRemoval))), inserted: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneInsertion))), moved: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneRelocation))), modified: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneModification))) });
export const parseDin16798ZoneRemoval: NormWireReader<Din16798ZoneRemoval> = normWireObject<Din16798ZoneRemoval>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
export const parseDin16798ZoneInsertion: NormWireReader<Din16798ZoneInsertion> = normWireObject<Din16798ZoneInsertion>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), row: normWireRequired(parseDin16798ZoneDocument) });
export const parseDin16798ZoneRelocation: NormWireReader<Din16798ZoneRelocation> = normWireObject<Din16798ZoneRelocation>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
export const parseDin16798ZoneModification: NormWireReader<Din16798ZoneModification> = normWireObject<Din16798ZoneModification>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseDin16798ZonePatch)) });
export const parseDin16798ZonePatch: NormWireReader<Din16798ZonePatch> = normWireObject<Din16798ZonePatch>({ name: normWireDefault(normWireNullable(normWireString), () => null), usageType: normWireDefault(normWireNullable(normWireString), () => null), floorAreaM2: normWireDefault(normWireNullable(normWireNumber), () => null), occupants: normWireDefault(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), () => null), comfortCategory: normWireDefault(normWireNullable(normWireString), () => null), pollutionClass: normWireDefault(normWireNullable(normWireString), () => null), comfortModel: normWireDefault(normWireNullable(normWireString), () => null), tOpWinterC: normWireDefault(normWireNullable(normWireNumber), () => null), tOpSummerC: normWireDefault(normWireNullable(normWireNumber), () => null), airSpeedMS: normWireDefault(normWireNullable(normWireNumber), () => null), clothingClo: normWireDefault(normWireNullable(normWireNumber), () => null), metabolicRateMet: normWireDefault(normWireNullable(normWireNumber), () => null), rhPercent: normWireDefault(normWireNullable(normWireNumber), () => null), outdoorAirSuppliedM3H: normWireDefault(normWireNullable(normWireNumber), () => null), co2Ppm: normWireDefault(normWireNullable(normWireNumber), () => null), illuminanceLx: normWireDefault(normWireNullable(normWireNumber), () => null), noiseDb: normWireDefault(normWireNullable(normWireNumber), () => null), turbulenceIntensityPercent: normWireDefault(normWireNullable(normWireNumber), () => null), ventMethod: normWireDefault(normWireNullable(normWireString), () => null), ventSystemId: normWireDefault(normWireNullable(normWireString), () => null), mechanicalCooling: normWireDefault(normWireNullable(parseDin16798MechanicalCooling), () => null), unoccupiedVentilation: normWireDefault(normWireNullable(normWireRef(() => parseDin16798UnoccupiedVentilation)), () => null), clearUnoccupiedVentilation: normWireDefault(normWireNullable(normWireBoolean), () => null), hourlyComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798HourlyComfortEvidence)), () => null), clearHourlyComfort: normWireDefault(normWireNullable(normWireBoolean), () => null), localThermalComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798LocalThermalComfortEvidence)), () => null), clearLocalThermalComfort: normWireDefault(normWireNullable(normWireBoolean), () => null), ventilationEffectiveness: normWireDefault(normWireNullable(normWireNumber), () => null), clearVentilationEffectiveness: normWireDefault(normWireNullable(normWireBoolean), () => null), ventilationEffectivenessReference: normWireDefault(normWireNullable(normWireString), () => null), clearVentilationEffectivenessReference: normWireDefault(normWireNullable(normWireBoolean), () => null), localAirTemperatureC: normWireDefault(normWireNullable(normWireNumber), () => null), clearLocalAirTemperatureC: normWireDefault(normWireNullable(normWireBoolean), () => null) });
export const parseDin16798VentSystemDelta: NormWireReader<Din16798VentSystemDelta> = normWireObject<Din16798VentSystemDelta>({ removed: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemRemoval))), inserted: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemInsertion))), moved: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemRelocation))), modified: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemModification))) });
export const parseDin16798VentSystemRemoval: NormWireReader<Din16798VentSystemRemoval> = normWireObject<Din16798VentSystemRemoval>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
export const parseDin16798VentSystemInsertion: NormWireReader<Din16798VentSystemInsertion> = normWireObject<Din16798VentSystemInsertion>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), row: normWireRequired(parseDin16798VentSystemDocument) });
export const parseDin16798VentSystemRelocation: NormWireReader<Din16798VentSystemRelocation> = normWireObject<Din16798VentSystemRelocation>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
export const parseDin16798VentSystemModification: NormWireReader<Din16798VentSystemModification> = normWireObject<Din16798VentSystemModification>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseDin16798VentSystemPatch)) });
export const parseDin16798VentSystemPatch: NormWireReader<Din16798VentSystemPatch> = normWireObject<Din16798VentSystemPatch>({ name: normWireDefault(normWireNullable(normWireString), () => null), systemType: normWireDefault(normWireNullable(normWireString), () => null), sfpWM3S: normWireDefault(normWireNullable(normWireNumber), () => null), sfpRequiredClass: normWireDefault(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), () => null), heatRecoveryEta: normWireDefault(normWireNullable(normWireNumber), () => null), odaClass: normWireDefault(normWireNullable(normWireString), () => null), filterSupClass: normWireDefault(normWireNullable(normWireString), () => null), yearsSinceInspection: normWireDefault(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), () => null), humidificationRequiredKgH: normWireDefault(normWireNullable(normWireNumber), () => null), humidificationProvidedKgH: normWireDefault(normWireNullable(normWireNumber), () => null), fanQVM3S: normWireDefault(normWireNullable(normWireNumber), () => null), fanTRunH: normWireDefault(normWireNullable(normWireNumber), () => null), ductClass: normWireDefault(normWireNullable(normWireString), () => null), ductTestPressurePa: normWireDefault(normWireNullable(normWireNumber), () => null), ductLeakageM3SM2: normWireDefault(normWireNullable(normWireNumber), () => null), designAirflowM3H: normWireDefault(normWireNullable(normWireNumber), () => null), inspectionEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798VentilationInspectionEvidence)), () => null), clearInspectionEvidence: normWireDefault(normWireNullable(normWireBoolean), () => null), monthlyFanEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798MonthlyFanEvidence)), () => null), clearMonthlyFanEvidence: normWireDefault(normWireNullable(normWireBoolean), () => null) });
