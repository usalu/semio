/** 📸️ `Din16798Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Hand-kept twin
 * of `./🔣️.json`; readers refuse every bound, pattern and item count the schema forbids.
 * @see ./🔣️.json */
import { normWireArray, normWireBoolean, normWireDefault, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWirePattern, normWireRange, type NormWireReader, normWireRef, normWireRefuse, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface Din16798Snapshot {
  annex: "En" | "De";
  thetaRmC: number;
  outdoorCo2Ppm: number;
  zones: Din16798ZoneDocument[];
  ventSystems: Din16798VentSystemDocument[];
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

export interface Din16798ZoneDocument {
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
  ventilationEffectiveness: number | null;
  ventilationEffectivenessReference: string | null;
  localAirTemperatureC: number | null;
  mechanicalCooling: Din16798MechanicalCooling;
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

export interface Din16798VentSystemDocument {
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
  fanPerformanceTestReference: string | null;
  onSiteInspectedScope: string | null;
  onSiteMeasurementCount: number | null;
  onSiteSamplingReference: string | null;
  ahuPressureBeforePa: number | null;
  ahuPressureAfterPa: number | null;
  filterPressureBeforePa: number | null;
  filterPressureAfterPa: number | null;
  method1PressureTestReference: string | null;
  heatExchangerState: "unknown" | "absent" | "present" | "inaccessible" | null;
  heatExchangerScope: string | null;
  heatExchangerCondition: string | null;
  heatExchangerCleanliness: string | null;
  heatExchangerReference: string | null;
  filterServiceFrequency: string | null;
  filterTimeSinceService: string | null;
  filterRecordComparison: string | null;
  filterServiceReference: string | null;
  airTerminalScope: string | null;
  airTerminalCleanliness: string | null;
  airTerminalFunction: string | null;
  airTerminalAdequacy: string | null;
  airDeliveryOccupantConcerns: string | null;
  airTerminalReference: string | null;
  inspectionMethod: "method1" | "method2" | null;
  filterGaugeStatus: "unknown" | "absent" | "present" | "inaccessible" | null;
  filterGaugeFindings: string | null;
  filterWarningStatus: "unknown" | "absent" | "present" | "inaccessible" | null;
  filterWarningFindings: string | null;
  filterMonitoringReference: string | null;
  gasMitigationState: "unknown" | "absent" | "present" | "inaccessible" | null;
  gasMitigationOperation: "unknown" | "running" | "stopped" | null;
  gasMitigationScope: string | null;
  gasMitigationReference: string | null;
  documentationDeficiencies: string | null;
  documentationSitePriorities: string | null;
  documentationAsBuiltComparison: string | null;
  documentationReviewReference: string | null;
  ductworkState: "unknown" | "absent" | "present" | "inaccessible" | null;
  ductworkScope: string | null;
  ductworkCondition: string | null;
  ductworkIntegrity: string | null;
  ductworkCleanliness: string | null;
  ductworkReference: string | null;
  noiseObservationState: "unknown" | "absent" | "present" | "inaccessible" | null;
  noiseObservationScope: string | null;
  noiseProbableCause: string | null;
  noiseObservationReference: string | null;
  accessLimitationsState: "unknown" | "absent" | "present" | "inaccessible" | null;
  accessLimitationsScope: string | null;
  accessLimitationsReason: string | null;
  accessLimitationsReference: string | null;
  maintenanceScopeState: "unknown" | "absent" | "present" | "inaccessible" | null;
  maintenanceScopeAspects: string | null;
  maintenanceScopeEvidence: string | null;
  maintenanceScopeReference: string | null;
  terminalMeasurementState: "unknown" | "absent" | "present" | "inaccessible" | null;
  terminalMeasurementScope: string | null;
  terminalSelectionGuidance: string | null;
  terminalSelectionReference: string | null;
  method2Level1Agreement: "agreed" | "notAgreed" | "unknown" | null;
  method2OnSiteVisit: "completed" | "notCompleted" | "unknown" | null;
  method2SystemParameters: string | null;
  method2EfficiencyValues: string | null;
  method2Level1Reference: string | null;
  ahuObservationState: "unknown" | "absent" | "present" | "inaccessible" | null;
  ahuObservationScope: string | null;
  ahuObservationCondition: string | null;
  ahuCasingTightness: string | null;
  ahuCleanliness: string | null;
  ahuObservationReference: string | null;
  coolingSpecificLoadWm2: number | null;
  coolingSpecificCapacityWm2: number | null;
  coolingSpecificAreaBasis: string | null;
  coolingLoadReference: string | null;
  coolingCapacityReference: string | null;
  meterPresence: "unknown" | "absent" | "present" | "inaccessible" | null;
  meterRecords: "unknown" | "unavailable" | "regular" | null;
  meterUseConsistency: "unknown" | "notAssessed" | "consistent" | "inconsistent" | null;
  meterEvidenceReference: string | null;
  meterRecordingRecommendation: string | null;
  meterReductionRecommendation: string | null;
  refrigerationParameterAssessment: "unknown" | "noneIdentified" | "identified" | null;
  refrigerationParameters: string | null;
  refrigerationParameterReference: string | null;
  coolingSizingApplicability: "unknown" | "applicable" | "notApplicable" | "inaccessible" | null;
  coolingSizingScope: string | null;
  coolingSizingMethod: string | null;
  coolingSizingFactors: string | null;
  coolingSizingConclusion: string | null;
  coolingSizingUncertainty: string | null;
  coolingSizingInspector: string | null;
  coolingSizingReference: string | null;
}

export type Din16798AnnexChoice = "En" | "De";

export type Din16798MechanicalCooling = "unknown" | "present" | "absent";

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

export const parseDin16798Snapshot: NormWireReader<Din16798Snapshot> = normWireObject<Din16798Snapshot>({ annex: normWireRequired(normWireLiteral("En", "De")), thetaRmC: normWireRequired(normWireNumber), outdoorCo2Ppm: normWireRequired(normWireNumber), zones: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneDocument))), ventSystems: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemDocument))), envelopeN50HInv: normWireRequired(normWireNumber), envelopeVolumeM3: normWireRequired(normWireNumber), cellarAreaM2: normWireRequired(normWireNumber), cellarVentilationM3H: normWireRequired(normWireNumber), nightSetbackK: normWireRequired(normWireNumber), envelopePressureTest: normWireDefault(normWireNullable(normWireRef(() => parseDin16798EnvelopePressureTestEvidence)), () => null), siteWind: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SiteWindEvidence)), () => null), steadyPressure: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SteadyPressureEvidence)), () => null) });
export const parseDin16798SiteWindEvidence: NormWireReader<Din16798SiteWindEvidence> = normWireObject({ referenceWindSpeedMps:normWireRequired(normWireRange(normWireNumber, {"minimum":0})), siteRoughnessFactor:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), siteTopographyFactor:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), meteorologicalRoughnessFactor:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), meteorologicalTopographyFactor:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), weatherReference:normWireRequired(normWirePattern(normWireString, "\\S")), exposureReference:normWireRequired(normWirePattern(normWireString, "\\S")) });
export const parseDin16798SteadyPressurePath: NormWireReader<Din16798SteadyPressurePath> = normWireObject({ id:normWireRequired(normWirePattern(normWireString, "\\S")), kind:normWireRequired(normWireLiteral("envelopeLeakage","vent","window")), heightM:normWireRequired(normWireRange(normWireNumber, {"minimum":0})), windPressureCoefficient:normWireRequired(normWireNumber), flowCoefficientM3HPaN:normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pressureExponent:normWireRequired(normWireRange(normWireNumber, {"maximum":1,"exclusiveMinimum":0})), reference:normWireRequired(normWirePattern(normWireString, "\\S")) });
/** 🌀️ The schema's `contains`: a condition needs at least one path that lets air through. */
const parseDin16798SteadyPressurePaths: NormWireReader<Din16798SteadyPressurePath[]> = (value, at = "$") => {
  const paths = normWireArray(parseDin16798SteadyPressurePath, 1)(value, at);
  return paths.some((path) => path.flowCoefficientM3HPaN > 0) ? paths : normWireRefuse(at, "no path has a flow coefficient above 0");
};
export const parseDin16798SteadyPressureEvidence: NormWireReader<Din16798SteadyPressureEvidence> = normWireObject({ zoneId:normWireRequired(normWirePattern(normWireString, "\\S")), referenceTemperatureK:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), referenceDensityKgM3:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), outsideTemperatureK:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), insideTemperatureK:normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), supplyKgH:normWireRequired(normWireRange(normWireNumber, {"minimum":0})), extractKgH:normWireRequired(normWireRange(normWireNumber, {"minimum":0})), paths:normWireRequired(parseDin16798SteadyPressurePaths), conditionReference:normWireRequired(normWirePattern(normWireString, "\\S")), siteWindWeatherReference:normWireRequired(normWirePattern(normWireString, "\\S")) });
export const parseDin16798EnvelopePressureTestEvidence: NormWireReader<Din16798EnvelopePressureTestEvidence> = normWireObject<Din16798EnvelopePressureTestEvidence>({ permeabilityM3HM2: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), referenceAreaM2: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), referencePressurePa: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), pressureExponent: normWireRequired(normWireRange(normWireNumber, {"maximum":1,"exclusiveMinimum":0})), testReference: normWireRequired(normWirePattern(normWireString, "\\S")) });
export const parseDin16798ZoneDocument: NormWireReader<Din16798ZoneDocument> = normWireObject<Din16798ZoneDocument>({ id: normWireRequired(normWireString), name: normWireRequired(normWireString), usageType: normWireRequired(normWireString), floorAreaM2: normWireRequired(normWireNumber), occupants: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), comfortCategory: normWireRequired(normWireString), pollutionClass: normWireRequired(normWireString), comfortModel: normWireRequired(normWireString), tOpWinterC: normWireRequired(normWireNumber), tOpSummerC: normWireRequired(normWireNumber), airSpeedMS: normWireRequired(normWireNumber), clothingClo: normWireRequired(normWireNumber), metabolicRateMet: normWireRequired(normWireNumber), rhPercent: normWireRequired(normWireNumber), outdoorAirSuppliedM3H: normWireRequired(normWireNumber), co2Ppm: normWireRequired(normWireNumber), illuminanceLx: normWireRequired(normWireNumber), noiseDb: normWireRequired(normWireNumber), turbulenceIntensityPercent: normWireRequired(normWireNumber), ventMethod: normWireRequired(normWireString), ventSystemId: normWireRequired(normWireString), unoccupiedVentilation: normWireDefault(normWireNullable(normWireRef(() => parseDin16798UnoccupiedVentilation)), () => null), hourlyComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798HourlyComfortEvidence)), () => null), localThermalComfort: normWireDefault(normWireNullable(normWireRef(() => parseDin16798LocalThermalComfortEvidence)), () => null), ventilationEffectiveness: normWireDefault(normWireNullable(normWireNumber), () => null), ventilationEffectivenessReference: normWireDefault(normWireNullable(normWireString), () => null), localAirTemperatureC: normWireDefault(normWireNullable(normWireNumber), () => null), mechanicalCooling: normWireRequired(normWireRef(() => parseDin16798MechanicalCooling)) });
export const parseDin16798UnoccupiedVentilation: NormWireReader<Din16798UnoccupiedVentilation> = normWireObject<Din16798UnoccupiedVentilation>({ operation: normWireRequired(normWireLiteral("nonResidentialPurge", "nonResidentialReduced", "residentialReduced", "residentialShutdown")), assessedAreaM2: normWireRequired(normWireNumber), zoneVolumeM3: normWireRequired(normWireNumber), minutesBeforeOccupancy: normWireRequired(normWireNumber), residentialDesignRateLPerSM2: normWireRequired(normWireNumber), outdoorAirM3H: normWireRequired(normWireNumber) });
export const parseDin16798VentSystemDocument: NormWireReader<Din16798VentSystemDocument> = normWireObject<Din16798VentSystemDocument>({ id: normWireRequired(normWireString), name: normWireRequired(normWireString), systemType: normWireRequired(normWireString), sfpWM3S: normWireRequired(normWireNumber), sfpRequiredClass: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), heatRecoveryEta: normWireRequired(normWireNumber), odaClass: normWireRequired(normWireString), filterSupClass: normWireRequired(normWireString), yearsSinceInspection: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), humidificationRequiredKgH: normWireRequired(normWireNumber), humidificationProvidedKgH: normWireRequired(normWireNumber), fanQVM3S: normWireRequired(normWireNumber), fanTRunH: normWireRequired(normWireNumber), ductClass: normWireRequired(normWireString), ductTestPressurePa: normWireRequired(normWireNumber), ductLeakageM3SM2: normWireRequired(normWireNumber), designAirflowM3H: normWireRequired(normWireNumber), inspectionEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798VentilationInspectionEvidence)), () => null), monthlyFanEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798MonthlyFanEvidence)), () => null) });
export const parseDin16798HourlyComfortEvidence: NormWireReader<Din16798HourlyComfortEvidence> = normWireObject<Din16798HourlyComfortEvidence>({
  simulationValidation: normWireRequired(normWireString),
  testReferenceYear: normWireRequired(normWireString),
  referencePoint: normWireRequired(normWireString),
  temperatureStratified: normWireRequired(normWireBoolean),
  referenceHeightM: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})),
  referenceHeightJustification: normWireRequired(normWireString),
  adjustableClothing: normWireRequired(normWireBoolean),
  samples: normWireRequired(normWireArray(normWireRef(() => parseDin16798HourlyComfortSample), 8760, 8760)),
});
export const parseDin16798HourlyComfortSample: NormWireReader<Din16798HourlyComfortSample> = normWireObject<Din16798HourlyComfortSample>({
  outdoorMeanC: normWireRequired(normWireNumber),
  operativeC: normWireRequired(normWireNumber),
  occupiedFraction: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})),
});
export const parseDin16798AnnexChoice: NormWireReader<Din16798AnnexChoice> = normWireLiteral("En", "De");
export const parseDin16798MechanicalCooling: NormWireReader<Din16798MechanicalCooling> = normWireLiteral("unknown", "present", "absent");

export const parseDin16798LocalThermalComfortEvidence: NormWireReader<Din16798LocalThermalComfortEvidence> = normWireObject<Din16798LocalThermalComfortEvidence>({ occupiedZoneBasis: normWireRequired(normWireString), headAirTemperatureC: normWireRequired(normWireNullable(normWireNumber)), ankleAirTemperatureC: normWireRequired(normWireNullable(normWireNumber)), floorSurfaceTemperatureC: normWireRequired(normWireNullable(normWireNumber)), warmCeilingAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), coolWallAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), coolCeilingAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))), warmWallAsymmetryK: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });

export const parseDin16798MonthlyFanEvidence: NormWireReader<Din16798MonthlyFanEvidence> = normWireObject<Din16798MonthlyFanEvidence>({ scope: normWireRequired(normWireString), reference: normWireRequired(normWireString), year: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), m01Hours: normWireRequired(normWireNullable(normWireNumber)), m02Hours: normWireRequired(normWireNullable(normWireNumber)), m03Hours: normWireRequired(normWireNullable(normWireNumber)), m04Hours: normWireRequired(normWireNullable(normWireNumber)), m05Hours: normWireRequired(normWireNullable(normWireNumber)), m06Hours: normWireRequired(normWireNullable(normWireNumber)), m07Hours: normWireRequired(normWireNullable(normWireNumber)), m08Hours: normWireRequired(normWireNullable(normWireNumber)), m09Hours: normWireRequired(normWireNullable(normWireNumber)), m10Hours: normWireRequired(normWireNullable(normWireNumber)), m11Hours: normWireRequired(normWireNullable(normWireNumber)), m12Hours: normWireRequired(normWireNullable(normWireNumber)), supplyPowerKw: normWireRequired(normWireNullable(normWireNumber)), extractPowerKw: normWireRequired(normWireNullable(normWireNumber)), controlFactor: normWireRequired(normWireNullable(normWireNumber)) });

export const parseDin16798VentilationInspectionEvidence: NormWireReader<Din16798VentilationInspectionEvidence> = normWireObject<Din16798VentilationInspectionEvidence>({ originalDocuments: normWireRequired(normWireLiteral("unknown", "noneAvailable", "availableUnassessed", "reviewed")), subsequentAlterations: normWireRequired(normWireLiteral("unknown", "noneKnown", "noneAvailable", "availableUnassessed", "reviewed")), originalDocumentsBasis: normWireRequired(normWireString), subsequentAlterationsBasis: normWireRequired(normWireString), designDocumentation: normWireRequired(normWireString), systemCharacteristics: normWireRequired(normWireString), operationsAndMaintenance: normWireRequired(normWireString), visualSurvey: normWireRequired(normWireString), inspectionReport: normWireRequired(normWireString), recommendations: normWireRequired(normWireString), supplyAirflowM3H: normWireDefault(normWireNullable(normWireNumber), () => null), supplyAirflowReference: normWireDefault(normWireString, () => ""), extractAirflowM3H: normWireDefault(normWireNullable(normWireNumber), () => null), extractAirflowReference: normWireDefault(normWireString, () => ""), buildingUsePeriods: normWireDefault(normWireString, () => ""), controlOperatingPeriods: normWireDefault(normWireString, () => ""), operatingPeriodComparison: normWireDefault(normWireString, () => ""), fanPowerKw: normWireDefault(normWireNullable(normWireNumber), () => null), fanPowerReference: normWireDefault(normWireNullable(normWireString), () => null), filterFindings: normWireDefault(normWireNullable(normWireString), () => null), fanPerformanceTestReference: normWireDefault(normWireNullable(normWireString), () => null), onSiteInspectedScope: normWireDefault(normWireNullable(normWireString), () => null), onSiteMeasurementCount: normWireDefault(normWireNullable(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), () => null), onSiteSamplingReference: normWireDefault(normWireNullable(normWireString), () => null), ahuPressureBeforePa: normWireDefault(normWireNullable(normWireNumber), () => null), ahuPressureAfterPa: normWireDefault(normWireNullable(normWireNumber), () => null), filterPressureBeforePa: normWireDefault(normWireNullable(normWireNumber), () => null), filterPressureAfterPa: normWireDefault(normWireNullable(normWireNumber), () => null), method1PressureTestReference: normWireDefault(normWireNullable(normWireString), () => null), heatExchangerState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), heatExchangerScope: normWireDefault(normWireNullable(normWireString), () => null), heatExchangerCondition: normWireDefault(normWireNullable(normWireString), () => null), heatExchangerCleanliness: normWireDefault(normWireNullable(normWireString), () => null), heatExchangerReference: normWireDefault(normWireNullable(normWireString), () => null), filterServiceFrequency: normWireDefault(normWireNullable(normWireString), () => null), filterTimeSinceService: normWireDefault(normWireNullable(normWireString), () => null), filterRecordComparison: normWireDefault(normWireNullable(normWireString), () => null), filterServiceReference: normWireDefault(normWireNullable(normWireString), () => null), airTerminalScope: normWireDefault(normWireNullable(normWireString), () => null), airTerminalCleanliness: normWireDefault(normWireNullable(normWireString), () => null), airTerminalFunction: normWireDefault(normWireNullable(normWireString), () => null), airTerminalAdequacy: normWireDefault(normWireNullable(normWireString), () => null), airDeliveryOccupantConcerns: normWireDefault(normWireNullable(normWireString), () => null), airTerminalReference: normWireDefault(normWireNullable(normWireString), () => null), inspectionMethod: normWireDefault(normWireNullable(normWireLiteral("method1", "method2")), () => null), filterGaugeStatus: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), filterGaugeFindings: normWireDefault(normWireNullable(normWireString), () => null), filterWarningStatus: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), filterWarningFindings: normWireDefault(normWireNullable(normWireString), () => null), filterMonitoringReference: normWireDefault(normWireNullable(normWireString), () => null), gasMitigationState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), gasMitigationOperation: normWireDefault(normWireNullable(normWireLiteral("unknown", "running", "stopped")), () => null), gasMitigationScope: normWireDefault(normWireNullable(normWireString), () => null), gasMitigationReference: normWireDefault(normWireNullable(normWireString), () => null), documentationDeficiencies: normWireDefault(normWireNullable(normWireString), () => null), documentationSitePriorities: normWireDefault(normWireNullable(normWireString), () => null), documentationAsBuiltComparison: normWireDefault(normWireNullable(normWireString), () => null), documentationReviewReference: normWireDefault(normWireNullable(normWireString), () => null), ductworkState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), ductworkScope: normWireDefault(normWireNullable(normWireString), () => null), ductworkCondition: normWireDefault(normWireNullable(normWireString), () => null), ductworkIntegrity: normWireDefault(normWireNullable(normWireString), () => null), ductworkCleanliness: normWireDefault(normWireNullable(normWireString), () => null), ductworkReference: normWireDefault(normWireNullable(normWireString), () => null), noiseObservationState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), noiseObservationScope: normWireDefault(normWireNullable(normWireString), () => null), noiseProbableCause: normWireDefault(normWireNullable(normWireString), () => null), noiseObservationReference: normWireDefault(normWireNullable(normWireString), () => null), accessLimitationsState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), accessLimitationsScope: normWireDefault(normWireNullable(normWireString), () => null), accessLimitationsReason: normWireDefault(normWireNullable(normWireString), () => null), accessLimitationsReference: normWireDefault(normWireNullable(normWireString), () => null), maintenanceScopeState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), maintenanceScopeAspects: normWireDefault(normWireNullable(normWireString), () => null), maintenanceScopeEvidence: normWireDefault(normWireNullable(normWireString), () => null), maintenanceScopeReference: normWireDefault(normWireNullable(normWireString), () => null), terminalMeasurementState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), terminalMeasurementScope: normWireDefault(normWireNullable(normWireString), () => null), terminalSelectionGuidance: normWireDefault(normWireNullable(normWireString), () => null), terminalSelectionReference: normWireDefault(normWireNullable(normWireString), () => null), method2Level1Agreement: normWireDefault(normWireNullable(normWireLiteral("agreed", "notAgreed", "unknown")), () => null), method2OnSiteVisit: normWireDefault(normWireNullable(normWireLiteral("completed", "notCompleted", "unknown")), () => null), method2SystemParameters: normWireDefault(normWireNullable(normWireString), () => null), method2EfficiencyValues: normWireDefault(normWireNullable(normWireString), () => null), method2Level1Reference: normWireDefault(normWireNullable(normWireString), () => null), ahuObservationState: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), ahuObservationScope: normWireDefault(normWireNullable(normWireString), () => null), ahuObservationCondition: normWireDefault(normWireNullable(normWireString), () => null), ahuCasingTightness: normWireDefault(normWireNullable(normWireString), () => null), ahuCleanliness: normWireDefault(normWireNullable(normWireString), () => null), ahuObservationReference: normWireDefault(normWireNullable(normWireString), () => null), coolingSpecificLoadWm2: normWireDefault(normWireNullable(normWireNumber), () => null), coolingSpecificCapacityWm2: normWireDefault(normWireNullable(normWireNumber), () => null), coolingSpecificAreaBasis: normWireDefault(normWireNullable(normWireString), () => null), coolingLoadReference: normWireDefault(normWireNullable(normWireString), () => null), coolingCapacityReference: normWireDefault(normWireNullable(normWireString), () => null), meterPresence: normWireDefault(normWireNullable(normWireLiteral("unknown", "absent", "present", "inaccessible")), () => null), meterRecords: normWireDefault(normWireNullable(normWireLiteral("unknown", "unavailable", "regular")), () => null), meterUseConsistency: normWireDefault(normWireNullable(normWireLiteral("unknown", "notAssessed", "consistent", "inconsistent")), () => null), meterEvidenceReference: normWireDefault(normWireNullable(normWireString), () => null), meterRecordingRecommendation: normWireDefault(normWireNullable(normWireString), () => null), meterReductionRecommendation: normWireDefault(normWireNullable(normWireString), () => null), refrigerationParameterAssessment: normWireDefault(normWireNullable(normWireLiteral("unknown", "noneIdentified", "identified")), () => null), refrigerationParameters: normWireDefault(normWireNullable(normWireString), () => null), refrigerationParameterReference: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingApplicability: normWireDefault(normWireNullable(normWireLiteral("unknown", "applicable", "notApplicable", "inaccessible")), () => null), coolingSizingScope: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingMethod: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingFactors: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingConclusion: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingUncertainty: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingInspector: normWireDefault(normWireNullable(normWireString), () => null), coolingSizingReference: normWireDefault(normWireNullable(normWireString), () => null) });
