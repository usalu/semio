/** 📸️ `Din16798Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireBoolean, normWireDefault, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface Din16798Snapshot {
  annex: "En" | "De";
  thetaRmC: number;
  outdoorCo2Ppm: number;
  zones: Din16798Zone[];
  ventSystems: Din16798VentSystem[];
  envelopeN50HInv: number;
  envelopeVolumeM3: number;
  cellarAreaM2: number;
  cellarVentilationM3H: number;
  nightSetbackK: number;
  envelopePressureTest: Din16798EnvelopePressureTestEvidence | null;
  siteWind: Din16798SiteWindEvidence | null;
  steadyPressure: Din16798SteadyPressureEvidence | null;
}

export interface Din16798SiteWindEvidence { referenceWindSpeedMps: number; siteRoughnessFactor: number; siteTopographyFactor: number; meteorologicalRoughnessFactor: number; meteorologicalTopographyFactor: number; weatherReference: string; exposureReference: string }
export interface Din16798SteadyPressurePath { id: string; kind: "envelopeLeakage" | "vent" | "window"; heightM: number; windPressureCoefficient: number; flowCoefficientM3HPaN: number; pressureExponent: number; reference: string }
export interface Din16798SteadyPressureEvidence { zoneId: string; referenceTemperatureK: number; referenceDensityKgM3: number; outsideTemperatureK: number; insideTemperatureK: number; supplyKgH: number; extractKgH: number; paths: Din16798SteadyPressurePath[]; conditionReference: string; siteWindWeatherReference: string }

export interface Din16798EnvelopePressureTestEvidence {
  permeabilityM3HM2: number;
  referenceAreaM2: number;
  referencePressurePa: number;
  pressureExponent: number;
  testReference: string;
}

export interface Din16798Zone {
  id: string;
  name: string;
  usageType: string;
  floorAreaM2: number;
  occupants: number;
  comfortCategory: string;
  pollutionClass: string;
  comfortModel: string;
  tOpWinterC: number;
  tOpSummerC: number;
  airSpeedMS: number;
  clothingClo: number;
  metabolicRateMet: number;
  rhPercent: number;
  outdoorAirSuppliedM3H: number;
  co2Ppm: number;
  illuminanceLx: number;
  noiseDb: number;
  turbulenceIntensityPercent: number;
  ventMethod: string;
  ventSystemId: string;
  unoccupiedVentilation: Din16798UnoccupiedVentilation | null;
  hourlyComfort: Din16798HourlyComfortEvidence | null;
  localThermalComfort: Din16798LocalThermalComfortEvidence | null;
}

export interface Din16798UnoccupiedVentilation {
  operation: "nonResidentialPurge" | "nonResidentialReduced" | "residentialReduced" | "residentialShutdown";
  assessedAreaM2: number;
  zoneVolumeM3: number;
  minutesBeforeOccupancy: number;
  residentialDesignRateLPerSM2: number;
  outdoorAirM3H: number;
}

export interface Din16798MonthlyFanEvidence {
  scope: string;
  reference: string;
  year: number;
  m01Hours: number | null;
  m02Hours: number | null;
  m03Hours: number | null;
  m04Hours: number | null;
  m05Hours: number | null;
  m06Hours: number | null;
  m07Hours: number | null;
  m08Hours: number | null;
  m09Hours: number | null;
  m10Hours: number | null;
  m11Hours: number | null;
  m12Hours: number | null;
  supplyPowerKw: number | null;
  extractPowerKw: number | null;
  controlFactor: number | null;
}

export interface Din16798VentSystem {
  id: string;
  name: string;
  systemType: string;
  sfpWM3S: number;
  sfpRequiredClass: number;
  heatRecoveryEta: number;
  odaClass: string;
  filterSupClass: string;
  yearsSinceInspection: number;
  humidificationRequiredKgH: number;
  humidificationProvidedKgH: number;
  fanQVM3S: number;
  fanTRunH: number;
  ductClass: string;
  ductTestPressurePa: number;
  ductLeakageM3SM2: number;
  designAirflowM3H: number;
  inspectionEvidence: Din16798VentilationInspectionEvidence | null;
  monthlyFanEvidence: Din16798MonthlyFanEvidence | null;
}

export interface Din16798VentilationInspectionEvidence {
  originalDocuments: "unknown" | "noneAvailable" | "availableUnassessed" | "reviewed";
  subsequentAlterations: "unknown" | "noneKnown" | "noneAvailable" | "availableUnassessed" | "reviewed";
  originalDocumentsBasis: string;
  subsequentAlterationsBasis: string;
  designDocumentation: string;
  systemCharacteristics: string;
  operationsAndMaintenance: string;
  visualSurvey: string;
  inspectionReport: string;
  recommendations: string;
  supplyAirflowM3H: number | null;
  supplyAirflowReference: string;
  extractAirflowM3H: number | null;
  extractAirflowReference: string;
  buildingUsePeriods: string;
  controlOperatingPeriods: string;
  operatingPeriodComparison: string;
  fanPowerKw: number | null;
  fanPowerReference: string | null;
  filterFindings: string | null;
}

export type Din16798AnnexChoice = "En" | "De";

export interface Din16798LocalThermalComfortEvidence {
  occupiedZoneBasis: string;
  headAirTemperatureC: number | null;
  ankleAirTemperatureC: number | null;
  floorSurfaceTemperatureC: number | null;
  warmCeilingAsymmetryK: number | null;
  coolWallAsymmetryK: number | null;
  coolCeilingAsymmetryK: number | null;
  warmWallAsymmetryK: number | null;
}

export interface Din16798HourlyComfortEvidence {
  simulationValidation: string;
  testReferenceYear: string;
  referencePoint: string;
  temperatureStratified: boolean;
  referenceHeightM: number;
  referenceHeightJustification: string;
  adjustableClothing: boolean;
  samples: Din16798HourlyComfortSample[];
}

export interface Din16798HourlyComfortSample {
  outdoorMeanC: number;
  operativeC: number;
  occupiedFraction: number;
}

export const parseDin16798Snapshot: NormWireReader<Din16798Snapshot> = normWireObject<Din16798Snapshot>({ annex: normWireRequired(normWireLiteral("En", "De")), thetaRmC: normWireRequired(normWireNumber), outdoorCo2Ppm: normWireRequired(normWireNumber), zones: normWireRequired(normWireArray(normWireRef(() => parseDin16798Zone))), ventSystems: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystem))), envelopeN50HInv: normWireRequired(normWireNumber), envelopeVolumeM3: normWireRequired(normWireNumber), cellarAreaM2: normWireRequired(normWireNumber), cellarVentilationM3H: normWireRequired(normWireNumber), nightSetbackK: normWireRequired(normWireNumber), envelopePressureTest: normWireDefault(normWireNullable(normWireRef(() => parseDin16798EnvelopePressureTestEvidence)), () => null), siteWind: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SiteWindEvidence)), () => null), steadyPressure: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SteadyPressureEvidence)), () => null) });
export const parseDin16798SiteWindEvidence: NormWireReader<Din16798SiteWindEvidence> = normWireObject({ referenceWindSpeedMps:normWireRequired(normWireNumber), siteRoughnessFactor:normWireRequired(normWireNumber), siteTopographyFactor:normWireRequired(normWireNumber), meteorologicalRoughnessFactor:normWireRequired(normWireNumber), meteorologicalTopographyFactor:normWireRequired(normWireNumber), weatherReference:normWireRequired(normWireString), exposureReference:normWireRequired(normWireString) });
export const parseDin16798SteadyPressurePath: NormWireReader<Din16798SteadyPressurePath> = normWireObject({ id:normWireRequired(normWireString), kind:normWireRequired(normWireLiteral("envelopeLeakage","vent","window")), heightM:normWireRequired(normWireNumber), windPressureCoefficient:normWireRequired(normWireNumber), flowCoefficientM3HPaN:normWireRequired(normWireNumber), pressureExponent:normWireRequired(normWireNumber), reference:normWireRequired(normWireString) });
export const parseDin16798SteadyPressureEvidence: NormWireReader<Din16798SteadyPressureEvidence> = normWireObject({ zoneId:normWireRequired(normWireString), referenceTemperatureK:normWireRequired(normWireNumber), referenceDensityKgM3:normWireRequired(normWireNumber), outsideTemperatureK:normWireRequired(normWireNumber), insideTemperatureK:normWireRequired(normWireNumber), supplyKgH:normWireRequired(normWireNumber), extractKgH:normWireRequired(normWireNumber), paths:normWireRequired(normWireArray(normWireRef(() => parseDin16798SteadyPressurePath))), conditionReference:normWireRequired(normWireString), siteWindWeatherReference:normWireRequired(normWireString) });
export const parseDin16798EnvelopePressureTestEvidence: NormWireReader<Din16798EnvelopePressureTestEvidence> = normWireObject<Din16798EnvelopePressureTestEvidence>({ permeabilityM3HM2: normWireRequired(normWireNumber), referenceAreaM2: normWireRequired(normWireNumber), referencePressurePa: normWireRequired(normWireNumber), pressureExponent: normWireRequired(normWireNumber), testReference: normWireRequired(normWireString) });
export const parseDin16798Zone: NormWireReader<Din16798Zone> = normWireObject<Din16798Zone>({ id: normWireRequired(normWireString), name: normWireRequired(normWireString), usageType: normWireRequired(normWireString), floorAreaM2: normWireRequired(normWireNumber), occupants: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), comfortCategory: normWireRequired(normWireString), pollutionClass: normWireRequired(normWireString), comfortModel: normWireRequired(normWireString), tOpWinterC: normWireRequired(normWireNumber), tOpSummerC: normWireRequired(normWireNumber), airSpeedMS: normWireRequired(normWireNumber), clothingClo: normWireRequired(normWireNumber), metabolicRateMet: normWireRequired(normWireNumber), rhPercent: normWireRequired(normWireNumber), outdoorAirSuppliedM3H: normWireRequired(normWireNumber), co2Ppm: normWireRequired(normWireNumber), illuminanceLx: normWireRequired(normWireNumber), noiseDb: normWireRequired(normWireNumber), turbulenceIntensityPercent: normWireRequired(normWireNumber), ventMethod: normWireRequired(normWireString), ventSystemId: normWireRequired(normWireString), unoccupiedVentilation: normWireDefault(normWireNullable(normWireRef(() => parseDin16798UnoccupiedVentilation)), () => null), hourlyComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798HourlyComfortEvidence)), () => null), localThermalComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798LocalThermalComfortEvidence)), () => null) });
export const parseDin16798UnoccupiedVentilation: NormWireReader<Din16798UnoccupiedVentilation> = normWireObject<Din16798UnoccupiedVentilation>({ operation: normWireRequired(normWireLiteral("nonResidentialPurge", "nonResidentialReduced", "residentialReduced", "residentialShutdown")), assessedAreaM2: normWireRequired(normWireNumber), zoneVolumeM3: normWireRequired(normWireNumber), minutesBeforeOccupancy: normWireRequired(normWireNumber), residentialDesignRateLPerSM2: normWireRequired(normWireNumber), outdoorAirM3H: normWireRequired(normWireNumber) });
export const parseDin16798VentSystem: NormWireReader<Din16798VentSystem> = normWireObject<Din16798VentSystem>({ id: normWireRequired(normWireString), name: normWireRequired(normWireString), systemType: normWireRequired(normWireString), sfpWM3S: normWireRequired(normWireNumber), sfpRequiredClass: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), heatRecoveryEta: normWireRequired(normWireNumber), odaClass: normWireRequired(normWireString), filterSupClass: normWireRequired(normWireString), yearsSinceInspection: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), humidificationRequiredKgH: normWireRequired(normWireNumber), humidificationProvidedKgH: normWireRequired(normWireNumber), fanQVM3S: normWireRequired(normWireNumber), fanTRunH: normWireRequired(normWireNumber), ductClass: normWireRequired(normWireString), ductTestPressurePa: normWireRequired(normWireNumber), ductLeakageM3SM2: normWireRequired(normWireNumber), designAirflowM3H: normWireRequired(normWireNumber), inspectionEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798VentilationInspectionEvidence)), () => null), monthlyFanEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798MonthlyFanEvidence)), () => null) });
export const parseDin16798HourlyComfortEvidence: NormWireReader<Din16798HourlyComfortEvidence> = normWireObject<Din16798HourlyComfortEvidence>({
  simulationValidation: normWireRequired(normWireString),
  testReferenceYear: normWireRequired(normWireString),
  referencePoint: normWireRequired(normWireString),
  temperatureStratified: normWireRequired(normWireBoolean),
  referenceHeightM: normWireRequired(normWireNumber),
  referenceHeightJustification: normWireRequired(normWireString),
  adjustableClothing: normWireRequired(normWireBoolean),
  samples: normWireRequired(normWireArray(normWireRef(() => parseDin16798HourlyComfortSample))),
});
export const parseDin16798HourlyComfortSample: NormWireReader<Din16798HourlyComfortSample> = normWireObject<Din16798HourlyComfortSample>({
  outdoorMeanC: normWireRequired(normWireNumber),
  operativeC: normWireRequired(normWireNumber),
  occupiedFraction: normWireRequired(normWireNumber),
});
export const parseDin16798AnnexChoice: NormWireReader<Din16798AnnexChoice> = normWireLiteral("En", "De");

export const parseDin16798LocalThermalComfortEvidence: NormWireReader<Din16798LocalThermalComfortEvidence> = normWireObject<Din16798LocalThermalComfortEvidence>({ occupiedZoneBasis: normWireRequired(normWireString), headAirTemperatureC: normWireRequired(normWireNullable(normWireNumber)), ankleAirTemperatureC: normWireRequired(normWireNullable(normWireNumber)), floorSurfaceTemperatureC: normWireRequired(normWireNullable(normWireNumber)), warmCeilingAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), coolWallAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), coolCeilingAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), warmWallAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });

export const parseDin16798MonthlyFanEvidence: NormWireReader<Din16798MonthlyFanEvidence> = normWireObject<Din16798MonthlyFanEvidence>({ scope: normWireRequired(normWireString), reference: normWireRequired(normWireString), year: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), m01Hours: normWireRequired(normWireNullable(normWireNumber)), m02Hours: normWireRequired(normWireNullable(normWireNumber)), m03Hours: normWireRequired(normWireNullable(normWireNumber)), m04Hours: normWireRequired(normWireNullable(normWireNumber)), m05Hours: normWireRequired(normWireNullable(normWireNumber)), m06Hours: normWireRequired(normWireNullable(normWireNumber)), m07Hours: normWireRequired(normWireNullable(normWireNumber)), m08Hours: normWireRequired(normWireNullable(normWireNumber)), m09Hours: normWireRequired(normWireNullable(normWireNumber)), m10Hours: normWireRequired(normWireNullable(normWireNumber)), m11Hours: normWireRequired(normWireNullable(normWireNumber)), m12Hours: normWireRequired(normWireNullable(normWireNumber)), supplyPowerKw: normWireRequired(normWireNullable(normWireNumber)), extractPowerKw: normWireRequired(normWireNullable(normWireNumber)), controlFactor: normWireRequired(normWireNullable(normWireNumber)) });

export const parseDin16798VentilationInspectionEvidence: NormWireReader<Din16798VentilationInspectionEvidence> = normWireObject<Din16798VentilationInspectionEvidence>({ originalDocuments: normWireRequired(normWireLiteral("unknown", "noneAvailable", "availableUnassessed", "reviewed")), subsequentAlterations: normWireRequired(normWireLiteral("unknown", "noneKnown", "noneAvailable", "availableUnassessed", "reviewed")), originalDocumentsBasis: normWireRequired(normWireString), subsequentAlterationsBasis: normWireRequired(normWireString), designDocumentation: normWireRequired(normWireString), systemCharacteristics: normWireRequired(normWireString), operationsAndMaintenance: normWireRequired(normWireString), visualSurvey: normWireRequired(normWireString), inspectionReport: normWireRequired(normWireString), recommendations: normWireRequired(normWireString), supplyAirflowM3H: normWireDefault(normWireNullable(normWireNumber), () => null), supplyAirflowReference: normWireDefault(normWireString, () => ""), extractAirflowM3H: normWireDefault(normWireNullable(normWireNumber), () => null), extractAirflowReference: normWireDefault(normWireString, () => ""), buildingUsePeriods: normWireDefault(normWireString, () => ""), controlOperatingPeriods: normWireDefault(normWireString, () => ""), operatingPeriodComparison: normWireDefault(normWireString, () => ""), fanPowerKw: normWireDefault(normWireNullable(normWireNumber), () => null), fanPowerReference: normWireDefault(normWireNullable(normWireString), () => null), filterFindings: normWireDefault(normWireNullable(normWireString), () => null) });
