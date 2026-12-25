/** 📸️ `Din18599Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireBoolean, normWireArray, normWireDefault, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, type NormWireReader, normWireRef, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface AirTreatmentEvidence { period: string; process: string; indicatorKwhPerM3H: number; airflowM3H: number; indicatorReference: string; airflowReference: string; scope: string; }
export const parseAirTreatmentEvidence: NormWireReader<AirTreatmentEvidence> = normWireObject<AirTreatmentEvidence>({period: normWireRequired(normWireLiteral("annual","01","02","03","04","05","06","07","08","09","10","11","12")), process: normWireRequired(normWireLiteral("heating","cooling","humidification","dehumidification")), indicatorKwhPerM3H: normWireRequired(normWireRange(normWireNumber,{minimum:0})), airflowM3H: normWireRequired(normWireRange(normWireNumber,{minimum:0})), indicatorReference: normWireRequired(normWireString), airflowReference: normWireRequired(normWireString), scope: normWireRequired(normWireLiteral("nonResidentialMechanicalOutsideAir"))});

export interface ThermalBridgeCorrectionEvidence {
  category: "A" | "B";
  coverageConfirmed: boolean;
  bridges: { id: string; source: string; lengthM: number; actualPsiWMk: number; referencePsiWMk: number | null; }[];
}

export const parseThermalBridgeCorrectionEvidence: NormWireReader<ThermalBridgeCorrectionEvidence> = normWireObject<ThermalBridgeCorrectionEvidence>({ category: normWireRequired(normWireLiteral("A", "B")), coverageConfirmed: normWireRequired(normWireBoolean), bridges: normWireRequired(normWireArray(normWireObject<{ id: string; source: string; lengthM: number; actualPsiWMk: number; referencePsiWMk: number | null; }>({ id: normWireRequired(normWireString), source: normWireRequired(normWireString), lengthM: normWireRequired(normWireNumber), actualPsiWMk: normWireRequired(normWireNumber), referencePsiWMk: normWireRequired(normWireNullable(normWireNumber)) }))) });

export interface Din18599Snapshot {
  buildingCategory: Din18599BuildingCategory;
  attachment: Din18599Attachment;
  useClass: Din18599UseClass;
  method: Din18599CalculationMethod;
  netFloorAreaM2: number;
  heatedVolumeM3: number;
  gegQpFactor: number;
  deltaUWbWM2k: number;
  thermalBridgeCorrection: ThermalBridgeCorrectionEvidence | null;
  airTreatmentEvidence: AirTreatmentEvidence | null;
  automationClass: Din18599AutomationClass;
  zones: ThermalZone[];
  elements: EnvelopeElement[];
  heating: { generationEfficiency: number; distributionEfficiency: number; storageEfficiency: number; transferEfficiency: number; energyCarrier: string; };
  dhw: DhwSystem;
  ventilation: { airflowM3H: number; heatRecoveryEta: number; fanPowerW: number; };
  cooling: { plant: { eer: number; energyCarrier: string; } | null; };
  lighting: { controlFactor: number; };
  renewables: Renewables;
  climate: { thetaEC: number[]; gHWM2: number[]; };
  climateTable: { childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; };
}

export interface PvMonthlyEvidence {
  meanPeakPowerKw: number;
  performanceFactor: number;
  planeIrradiationKwhM2: number[];
  operatingMode: PvOperatingMode;
}

export type PvOperatingMode = "siteUse" | "fullGridExport";

export interface WindPowerClass { upperMps: number | null; netPowerKw: number; }
export interface WindProductionEvidence { nearBuilding: boolean; hubHeightM: number; heightExponent: number; ratedPowerKw: number; windSpeedAt10mMps: number[]; windSource: string; powerSource: string; powerClasses: WindPowerClass[]; }

export interface Renewables {
  pvAreaM2: number;
  pvEfficiency: number;
  solarThermalKwhA: number;
  pvMonthly: PvMonthlyEvidence | null;
  heatLedCogeneration: HeatLedCogenerationEvidence | null;
  windProduction: WindProductionEvidence | null;
}

export interface CoolingSystem {
  plant: CoolingPlant | null;
}

export interface Din18599MonthlyClimate {
  thetaEC: number[];
  gHWM2: number[];
}

export interface VentilationSystem {
  airflowM3H: number;
  heatRecoveryEta: number;
  fanPowerW: number;
}

export type Din18599AutomationClass = "A" | "B" | "C" | "D";

export type Din18599BuildingCategory = "Residential" | "NonResidential";

export type Din18599UseClass = "Residential" | "Office" | "School" | "ResidentialUpToTwoDwellings" | "ResidentialMultifamily";

export interface LightingSystem {
  controlFactor: number;
}

export interface HeatingSystem {
  generationEfficiency: number;
  distributionEfficiency: number;
  storageEfficiency: number;
  transferEfficiency: number;
  energyCarrier: string;
}

export interface FacadeDaylightEvidence {roomDepthM:number;roomWidthM:number;openingWidthM:number;lintelHeightM:number;workPlaneHeightM:number;allowExtendedDepth:boolean;reference:string;}
export interface LightingRoomIndexEvidence {roomLengthM:number;roomWidthM:number;luminaireHeightM:number;workPlaneHeightM:number;reference:string;}
export const parseFacadeDaylightEvidence:NormWireReader<FacadeDaylightEvidence> = normWireObject<FacadeDaylightEvidence>({roomDepthM:normWireRequired(normWireNumber),roomWidthM:normWireRequired(normWireNumber),openingWidthM:normWireRequired(normWireNumber),lintelHeightM:normWireRequired(normWireNumber),workPlaneHeightM:normWireRequired(normWireNumber),allowExtendedDepth:normWireRequired(normWireBoolean),reference:normWireRequired(normWireString)});
export const parseLightingRoomIndexEvidence:NormWireReader<LightingRoomIndexEvidence> = normWireObject<LightingRoomIndexEvidence>({roomLengthM:normWireRequired(normWireNumber),roomWidthM:normWireRequired(normWireNumber),luminaireHeightM:normWireRequired(normWireNumber),workPlaneHeightM:normWireRequired(normWireNumber),reference:normWireRequired(normWireString)});
export interface ThermalZone {
  id: string;
  labelEn: string;
  labelDe: string;
  usageProfile: Din18599UsageProfile;
  areaM2: number;
  volumeM3: number;
  thetaIHeatC: number;
  thetaICoolC: number;
  occupants: number;
  internalGainsWM2: number;
  lightingPowerWM2: number;
  thermalMassClass: ThermalMassClass;
  cWirkWhM2k: number;
  fanSchedule: FanOperatingSchedule | null;
  occupancyProfile: OccupancyProfile | null;
  facadeDaylight: FacadeDaylightEvidence | null;
  lightingRoomIndex: LightingRoomIndexEvidence | null;
}

export interface DhwSystem {
  dwellingCount: number;
  specificDemandKwhPersonA: number;
  storageLossKwhA: number;
  distributionLossKwhA: number;
  energyCarrier: string;
}

export interface EnvelopeElement {
  id: string;
  labelEn: string;
  labelDe: string;
  kind: Din18599ElementKind;
  zoneId: string;
  areaM2: number;
  uValueWM2k: number;
  orientationDeg: number;
  tiltDeg: number;
  gValue: number;
  fc: number;
  transparentAreaRatio: number | null;
  adjacency: Din18599Adjacency;
}

export type Din18599CalculationMethod = "DetailedMonthly" | "Tabular";

export type Din18599Attachment = "Detached" | "SemiDetached" | "EndTerrace" | "MidTerrace";

export interface CoolingPlant {
  eer: number;
  energyCarrier: string;
}

export type FanOperatingSchedule = "individualOffice2018" | "groupOffice2018" | "classroomOrKindergarten2018";
export type OccupancyProfile = "individualOffice2018" | "groupOffice2018" | "openPlanOffice2018" | "meetingAndSeminar2018" | "serviceCounterHall2018" | "retail2018" | "refrigeratedFoodRetail2018" | "schoolClassroom2018" | "lectureHallAuditorium2018" | "patientBedroom2018" | "hotelRoom2018" | "canteen2018" | "restaurant2018" | "commercialKitchen2018" | "kitchenSupport2018" | "washrooms2018" | "otherOccupiedRoom2018" | "ancillaryRoom2018" | "circulation2018" | "storageTechnicalArchive2018" | "dataCentre2018" | "industrialHeavyWork2018" | "industrialMediumWork2018" | "industrialLightWork2018" | "spectatorArea2018" | "theatreFoyer2018" | "theatreStage2018" | "exhibitionAndCongress2018" | "museumConservation2018" | "libraryReading2018" | "libraryOpenAccess2018" | "libraryStorage2018" | "sportsHall2018" | "privateCarPark2018" | "publicCarPark2018" | "sauna2018" | "fitness2018" | "laboratory2018" | "diagnosisTreatment2018" | "specialistCare2018" | "generalCareCirculation2018" | "healthcarePractice2018" | "logisticsHall2018";
export const parseOccupancyProfile: NormWireReader<OccupancyProfile> = normWireLiteral("individualOffice2018", "groupOffice2018", "openPlanOffice2018", "meetingAndSeminar2018", "serviceCounterHall2018", "retail2018", "refrigeratedFoodRetail2018", "schoolClassroom2018", "lectureHallAuditorium2018", "patientBedroom2018", "hotelRoom2018", "canteen2018", "restaurant2018", "commercialKitchen2018", "kitchenSupport2018", "washrooms2018", "otherOccupiedRoom2018", "ancillaryRoom2018", "circulation2018", "storageTechnicalArchive2018", "dataCentre2018", "industrialHeavyWork2018", "industrialMediumWork2018", "industrialLightWork2018", "spectatorArea2018", "theatreFoyer2018", "theatreStage2018", "exhibitionAndCongress2018", "museumConservation2018", "libraryReading2018", "libraryOpenAccess2018", "libraryStorage2018", "sportsHall2018", "privateCarPark2018", "publicCarPark2018", "sauna2018", "fitness2018", "laboratory2018", "diagnosisTreatment2018", "specialistCare2018", "generalCareCirculation2018", "healthcarePractice2018", "logisticsHall2018");

export type ThermalMassClass = "Light" | "Medium" | "Heavy" | "Custom";

export type Din18599UsageProfile = "WFH" | "Office" | "School";

export type Din18599ElementKind = "Wall" | "Roof" | "Floor" | "Door" | "Window" | "CurtainWall" | "RoofGlazing" | "RoofDome" | "GlazedDoor" | "GroundSlabPerimeter" | "GroundSlabInterior" | "RoofWindow" | "RooflightStrip";

export type Din18599Adjacency = "Outdoor" | "Ground" | "Unheated" | "Heated" | "UnheatedAttic";

export const parseDin18599Snapshot: NormWireReader<Din18599Snapshot> = normWireObject<Din18599Snapshot>({ buildingCategory: normWireRequired(normWireRef(() => parseDin18599BuildingCategory)), attachment: normWireRequired(normWireRef(() => parseDin18599Attachment)), useClass: normWireRequired(normWireRef(() => parseDin18599UseClass)), method: normWireRequired(normWireRef(() => parseDin18599CalculationMethod)), netFloorAreaM2: normWireRequired(normWireNumber), heatedVolumeM3: normWireRequired(normWireNumber), gegQpFactor: normWireRequired(normWireNumber), deltaUWbWM2k: normWireRequired(normWireNumber), airTreatmentEvidence: normWireDefault(normWireNullable(parseAirTreatmentEvidence), () => null), thermalBridgeCorrection: normWireRequired(normWireNullable(parseThermalBridgeCorrectionEvidence)), automationClass: normWireRequired(normWireRef(() => parseDin18599AutomationClass)), zones: normWireRequired(normWireArray(normWireRef(() => parseThermalZone))), elements: normWireRequired(normWireArray(normWireRef(() => parseEnvelopeElement))), heating: normWireRequired(normWireObject<{ generationEfficiency: number; distributionEfficiency: number; storageEfficiency: number; transferEfficiency: number; energyCarrier: string; }>({ generationEfficiency: normWireRequired(normWireNumber), distributionEfficiency: normWireRequired(normWireNumber), storageEfficiency: normWireRequired(normWireNumber), transferEfficiency: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) })), dhw: normWireRequired(normWireObject<DhwSystem>({ dwellingCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), specificDemandKwhPersonA: normWireRequired(normWireNumber), storageLossKwhA: normWireRequired(normWireNumber), distributionLossKwhA: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) })), ventilation: normWireRequired(normWireObject<{ airflowM3H: number; heatRecoveryEta: number; fanPowerW: number; }>({ airflowM3H: normWireRequired(normWireNumber), heatRecoveryEta: normWireRequired(normWireNumber), fanPowerW: normWireRequired(normWireNumber) })), cooling: normWireRequired(normWireObject<{ plant: { eer: number; energyCarrier: string; } | null; }>({ plant: normWireRequired(normWireNullable(normWireObject<{ eer: number; energyCarrier: string; }>({ eer: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) }))) })), lighting: normWireRequired(normWireObject<{ controlFactor: number; }>({ controlFactor: normWireRequired(normWireNumber) })), renewables: normWireRequired(normWireRef(() => parseRenewables)), climate: normWireRequired(normWireObject<{ thetaEC: number[]; gHWM2: number[]; }>({ thetaEC: normWireRequired(normWireArray(normWireNumber, 12, 12)), gHWM2: normWireRequired(normWireArray(normWireRange(normWireNumber, {"minimum":0}), 12, 12)) })), climateTable: normWireRequired(normWireObject<{ childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; }>({ childId: normWireRequired(normWireString), target: normWireRequired(normWireObject<{ artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }>({ artifactId: normWireRequired(normWireString), dialect: normWireRequired(normWireObject<{ artifactKind: string; standard: string; subset: string; }>({ artifactKind: normWireRequired(normWireString), standard: normWireRequired(normWireString), subset: normWireRequired(normWireString) })) })) })) });
export const parseWindPowerClass: NormWireReader<WindPowerClass> = normWireObject<WindPowerClass>({ upperMps: normWireRequired(normWireNullable(normWireNumber)), netPowerKw: normWireRequired(normWireNumber) });
export const parseWindProductionEvidence: NormWireReader<WindProductionEvidence> = normWireObject<WindProductionEvidence>({ nearBuilding: normWireRequired(normWireBoolean), hubHeightM: normWireRequired(normWireNumber), heightExponent: normWireRequired(normWireNumber), ratedPowerKw: normWireRequired(normWireNumber), windSpeedAt10mMps: normWireRequired(normWireArray(normWireNumber, 12, 12)), windSource: normWireRequired(normWireString), powerSource: normWireRequired(normWireString), powerClasses: normWireRequired(normWireArray(parseWindPowerClass)) });
export interface HeatLedCogenerationEvidence { heatLed:boolean; annualDeliveredHeatKwh:number; networkEfficiency:number; cogenerationHeatShare:number; electricityToHeatRatio:number; cogenerationTotalEfficiency:number; peakHeatEfficiency:number; reference:string }
export const parseHeatLedCogenerationEvidence: NormWireReader<HeatLedCogenerationEvidence> = normWireObject<HeatLedCogenerationEvidence>({heatLed:normWireRequired(normWireBoolean),annualDeliveredHeatKwh:normWireRequired(normWireNumber),networkEfficiency:normWireRequired(normWireNumber),cogenerationHeatShare:normWireRequired(normWireNumber),electricityToHeatRatio:normWireRequired(normWireNumber),cogenerationTotalEfficiency:normWireRequired(normWireNumber),peakHeatEfficiency:normWireRequired(normWireNumber),reference:normWireRequired(normWireString)});
export const parseRenewables: NormWireReader<Renewables> = normWireObject<Renewables>({ pvAreaM2: normWireRequired(normWireNumber), pvEfficiency: normWireRequired(normWireNumber), solarThermalKwhA: normWireRequired(normWireNumber), pvMonthly: normWireDefault(normWireNullable(normWireRef(() => parsePvMonthlyEvidence)), () => null), heatLedCogeneration: normWireDefault(normWireNullable(parseHeatLedCogenerationEvidence), () => null), windProduction: normWireDefault(normWireNullable(parseWindProductionEvidence), () => null) });
export const parseCoolingSystem: NormWireReader<CoolingSystem> = normWireObject<CoolingSystem>({ plant: normWireDefault(normWireNullable(normWireRef(() => parseCoolingPlant)), () => null) });
export const parseDin18599MonthlyClimate: NormWireReader<Din18599MonthlyClimate> = normWireObject<Din18599MonthlyClimate>({ thetaEC: normWireRequired(normWireArray(normWireNumber, 12, 12)), gHWM2: normWireRequired(normWireArray(normWireRange(normWireNumber, {"minimum":0}), 12, 12)) });
export const parseVentilationSystem: NormWireReader<VentilationSystem> = normWireObject<VentilationSystem>({ airflowM3H: normWireRequired(normWireNumber), heatRecoveryEta: normWireRequired(normWireNumber), fanPowerW: normWireRequired(normWireNumber) });
export const parseDin18599AutomationClass: NormWireReader<Din18599AutomationClass> = normWireLiteral("A", "B", "C", "D");
export const parseDin18599BuildingCategory: NormWireReader<Din18599BuildingCategory> = normWireLiteral("Residential", "NonResidential");
export const parseDin18599UseClass: NormWireReader<Din18599UseClass> = normWireLiteral("Residential", "Office", "School", "ResidentialUpToTwoDwellings", "ResidentialMultifamily");
export const parseLightingSystem: NormWireReader<LightingSystem> = normWireObject<LightingSystem>({ controlFactor: normWireRequired(normWireNumber) });
export const parseHeatingSystem: NormWireReader<HeatingSystem> = normWireObject<HeatingSystem>({ generationEfficiency: normWireRequired(normWireNumber), distributionEfficiency: normWireRequired(normWireNumber), storageEfficiency: normWireRequired(normWireNumber), transferEfficiency: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) });
export const parseThermalZone: NormWireReader<ThermalZone> = normWireObject<ThermalZone>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), usageProfile: normWireRequired(normWireRef(() => parseDin18599UsageProfile)), areaM2: normWireRequired(normWireNumber), volumeM3: normWireRequired(normWireNumber), thetaIHeatC: normWireRequired(normWireNumber), thetaICoolC: normWireRequired(normWireNumber), occupants: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), internalGainsWM2: normWireRequired(normWireNumber), lightingPowerWM2: normWireRequired(normWireNumber), thermalMassClass: normWireDefault(normWireRef(() => parseThermalMassClass), () => "Medium"), cWirkWhM2k: normWireDefault(normWireNumber, () => 0), occupancyProfile: normWireDefault(normWireNullable(parseOccupancyProfile), () => null), fanSchedule: normWireDefault(normWireNullable(normWireRef(() => parseFanOperatingSchedule)), () => null), facadeDaylight: normWireDefault(normWireNullable(parseFacadeDaylightEvidence), () => null), lightingRoomIndex: normWireDefault(normWireNullable(parseLightingRoomIndexEvidence), () => null) });
export const parseDhwSystem: NormWireReader<DhwSystem> = normWireObject<DhwSystem>({ dwellingCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), specificDemandKwhPersonA: normWireRequired(normWireNumber), storageLossKwhA: normWireRequired(normWireNumber), distributionLossKwhA: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) });
export const parseEnvelopeElement: NormWireReader<EnvelopeElement> = normWireObject<EnvelopeElement>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseDin18599ElementKind)), zoneId: normWireRequired(normWireString), areaM2: normWireRequired(normWireNumber), uValueWM2k: normWireRequired(normWireNumber), orientationDeg: normWireRequired(normWireNumber), tiltDeg: normWireRequired(normWireNumber), gValue: normWireRequired(normWireNumber), fc: normWireRequired(normWireNumber), transparentAreaRatio: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1}))), adjacency: normWireRequired(normWireRef(() => parseDin18599Adjacency)) });
export const parseDin18599CalculationMethod: NormWireReader<Din18599CalculationMethod> = normWireLiteral("DetailedMonthly", "Tabular");
export const parseDin18599Attachment: NormWireReader<Din18599Attachment> = normWireLiteral("Detached", "SemiDetached", "EndTerrace", "MidTerrace");
export const parseCoolingPlant: NormWireReader<CoolingPlant> = normWireObject<CoolingPlant>({ eer: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) });
export const parseThermalMassClass: NormWireReader<ThermalMassClass> = normWireLiteral("Light", "Medium", "Heavy", "Custom");
export const parseDin18599UsageProfile: NormWireReader<Din18599UsageProfile> = normWireLiteral("WFH", "Office", "School");
export const parseDin18599ElementKind: NormWireReader<Din18599ElementKind> = normWireLiteral("Wall", "Roof", "Floor", "Door", "Window", "CurtainWall", "RoofGlazing", "RoofDome", "GlazedDoor", "GroundSlabPerimeter", "GroundSlabInterior", "RoofWindow", "RooflightStrip");
export const parseDin18599Adjacency: NormWireReader<Din18599Adjacency> = normWireLiteral("Outdoor", "Ground", "Unheated", "Heated", "UnheatedAttic");

export const parseFanOperatingSchedule: NormWireReader<FanOperatingSchedule> = normWireLiteral("individualOffice2018", "groupOffice2018", "classroomOrKindergarten2018");

export const parsePvOperatingMode: NormWireReader<PvOperatingMode> = normWireLiteral("siteUse", "fullGridExport");

export const parsePvMonthlyEvidence: NormWireReader<PvMonthlyEvidence> = normWireObject<PvMonthlyEvidence>({ meanPeakPowerKw: normWireRequired(normWireNumber), performanceFactor: normWireRequired(normWireNumber), planeIrradiationKwhM2: normWireRequired(normWireArray(normWireNumber, 12, 12)), operatingMode: normWireRequired(normWireRef(() => parsePvOperatingMode)) });
