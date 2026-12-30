/** 🧬️ `En1997Artifact` wire twin: the artifact document across its state lanes, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRef, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface En1997Artifact {
  /** @state artifact */
  structureId: string;
  /** @state artifact */
  geotechnicalCategory: number;
  /** @state artifact */
  designSituation: SituationChoice;
  /** @state artifact */
  designApproach: ApproachChoice;
  /** @state artifact */
  annex: "En" | "De";
  /** @state artifact */
  groundwaterLevel: number;
  /** @state artifact */
  investigationDepth: number;
  /** @state artifact */
  layers: SoilLayer[];
  /** @state artifact */
  footings: SpreadFoundation[];
  /** @state artifact */
  piles: Pile[];
  /** @state artifact */
  retainingWalls: RetainingWall[];
  /** @state artifact */
  slopes: Slope[];
  /** @state artifact */
  upliftCases: UpliftCase[];
  /** @state artifact */
  anchors: Anchor[];
  /** @state artifact */
  embeddedWalls: EmbeddedWall[];
  /** @state artifact */
  pileGroups: PileGroup[];
  /** @state artifact */
  labTests: LabTest[];
  /** @state artifact */
  layerWaters: LayerWater[];
  /** @state artifact */
  placements: Placement[];
  /** @state artifact */
  cases: CaseRow[];
  /** @state artifact */
  investigations: Investigation[];
  /** @state artifact */
  characteristicBases: CharacteristicBasis[];
}

export type SoilType = "sand" | "gravel" | "clay" | "silt" | "fill";

export interface SoilLayer {
  id: string;
  soilType: SoilType;
  depthTop: number;
  depthBottom: number;
  gamma: number;
  gammaPrime: number;
  phiPrimeDeg: number;
  cohesionEffective: number;
  cohesionUndrained: number;
  oedometricModulus: number;
  poissonRatio: number;
  cptQc: number;
  sptN: number;
  cptNkt: number;
}

export interface SpreadFoundation {
  id: string;
  width: number;
  length: number;
  embedment: number;
  baseInclinationDeg: number;
  settlementLimit: number;
  baseInterfaceFrictionDeg?: number | null;
  baseInterfaceReference?: string | null;
  loadCases: FoundationLoadCase[];
}

export type PileType = "bored" | "driven" | "cfa";

export interface PileVariableAction {
  id: string;
  category: VariableActionCategory;
  compression: number;
  tension: number;
}

export interface Pile {
  id: string;
  pileType: PileType;
  diameter: number;
  length: number;
  count: number;
  alphaS: number;
  unitShaftResistance: number;
  unitBaseResistance: number;
  compressionPermanent: number;
  tensionPermanent: number;
  variableActions: PileVariableAction[];
  bendingStiffnessEi: number;
  horizontalSubgradeModulus: number;
  lateralHeadLoad: number;
  elasticModulus: number;
  settlingThickness: number;
  negativeFrictionBeta: number;
  dynamicTestCount: number;
  dynamicResistanceMean: number;
  dynamicResistanceMin: number;
  hammerWeight: number;
  dropHeight: number;
  setPerBlow: number;
  elasticCompression: number;
  hammerEfficiency: number;
  concreteClass: PileConcreteClass;
  testProfiles: PileTestProfile[];
  shaftMobilisationSettlement?: number | null;
}

export type PileConcreteClass = "notGiven" | "c1215" | "c1620" | "c2025" | "c2530" | "c3037" | "c3545" | "c4050" | "c4555" | "c5060";

export type EarthPressureMode = "active" | "atRest" | "increasedActive";

export type WallMovement = "free" | "rigid" | "propped";

export interface RetainingWall {
  id: string;
  height: number;
  embedment: number;
  baseWidth: number;
  stemThickness: number;
  backfillPhiDeg: number;
  backfillGamma: number;
  wallFrictionDeg: number;
  earthPressureMode: EarthPressureMode;
  wallMovement: WallMovement;
  ocr: number;
  concreteGamma: number;
  surcharge: number;
  verticalPermanent: number;
  horizontalPermanent: number;
  seismicKh: number;
  seismicKv: number;
  reinforcementSpacing: number;
  reinforcementWidth: number;
  reinforcementFriction: number;
  backfillSlopeDeg?: number | null;
  backBatterDeg?: number | null;
  baseFrictionDeg?: number | null;
  backfillSaturatedGamma?: number | null;
  weightArm?: number | null;
}

export interface Slope {
  id: string;
  angleDeg: number;
  height: number;
  length: number;
  governingLayerId: string;
  circleCentreX: number;
  circleCentreZ: number;
  circleRadius: number;
  width: number;
  crestLoad?: number | null;
}

export interface UpliftVariableAction {
  id: string;
  category: VariableActionCategory;
  destabilizing: number;
}

export interface UpliftCase {
  id: string;
  permanentStabilizing: number;
  permanentDestabilizing: number;
  variableActions: UpliftVariableAction[];
  porePressure: number;
  totalStress: number;
}

export type TendonType = "strand" | "bar";

export interface Anchor {
  id: string;
  wallId: string;
  tendon: TendonType;
  headDepth: number;
  inclinationDeg: number;
  freeLength: number;
  fixedLength: number;
  fixedDiameter: number;
  bondStress: number;
  designForce: number;
  tendonYieldForce: number;
  minFreeLength: number;
  testFactor: number;
  tests: AnchorTest[];
  spacing?: number | null;
}

export type EmbeddedWallKind = "freeEarth" | "cantilever";

export interface EmbeddedWall {
  id: string;
  kind: EmbeddedWallKind;
  retainedHeight: number;
  embedment: number;
  propDepth: number;
  thickness: number;
  backfillGamma: number;
  phiDeg: number;
  deltaActiveDeg: number;
  deltaPassiveDeg: number;
  surcharge: number;
  undrainedStrength: number;
  passiveMobilisation?: number | null;
}

export interface PileGroup {
  id: string;
  pileId: string;
  rows: number;
  columns: number;
  spacing: number;
  capVertical: number;
  capMomentX: number;
  capMomentY: number;
  singleResistance: number;
  shaftCohesionSum: number;
  baseCohesion: number;
  blockBearingFactor?: number | null;
}

export type LabTestKind = "oedometer" | "triaxial" | "directShear";

export interface LabTest {
  id: string;
  layerId: string;
  kind: LabTestKind;
  voidRatio: number;
  preloadStress: number;
  drainageHeight: number;
  consolidationTime: number;
  compressionIndex: number;
  swellingIndex: number;
  stressIncrement: number;
  secondaryCompressionIndex: number;
  designLife: number;
  points: LabPoint[];
}

export interface LayerWater {
  id: string;
  layerId: string;
  piezometricDepth: number;
  permeability: number;
  headDifference: number;
  flowLength: number;
  wellRadius: number;
  wellWaterDepth: number;
  influenceRadius: number;
  wellCapacity: number;
}

export interface Placement {
  id: string;
  x: number;
  y: number;
  z: number;
  yaw: number;
}

export interface CaseRow {
  id: string;
  labelEn: string;
  labelDe: string;
  entryId: string;
  numbers: CaseNumber[];
  texts: CaseText[];
}

export interface CaseNumber {
  id: string;
  value: number;
}

export interface CaseText {
  id: string;
  value: string;
}

export interface LabPoint {
  id: string;
  normalStress: number;
  shearStress: number;
}

export interface AnchorTest {
  id: string;
  pullOutResistance: number;
}

export interface PileTestProfile {
  id: string;
  shaftResistance: number;
  baseResistance: number;
}

export type SituationChoice = "persistent" | "transient" | "accidental";

export type VariableActionCategory = "residential" | "office" | "congregation" | "retail" | "storage" | "trafficLight" | "trafficHeavy" | "roof" | "snow" | "snowHigh" | "wind" | "temperature" | "roadTraffic" | "footbridgeCrowd" | "railTraffic" | "windBridge" | "temperatureBridge" | "other";

export interface VariableAction {
  id: string;
  category: VariableActionCategory;
  vertical: number;
  horizontal: number;
  moment: number;
  horizontalLengthwise?: number | null;
  momentLengthwise?: number | null;
}

export type PrecautionConclusion = "adequate" | "inadequate";

export interface FoundationLoadCase {
  id: string;
  designSituation: SituationChoice;
  verticalPermanent: number;
  horizontalPermanent: number;
  momentPermanent: number;
  variableActions: VariableAction[];
  precautionReference?: string | null;
  precautionAssessment?: string | null;
  precautionConclusion?: PrecautionConclusion | null;
  horizontalPermanentLengthwise?: number | null;
  momentPermanentLengthwise?: number | null;
}

export type InvestigationKind = "borehole" | "cpt" | "spt";

export interface InvestigationReading {
  id: string;
  depth: number;
  measurement: number;
}

export interface Investigation {
  id: string;
  positionX: number;
  positionY: number;
  groundLevel: number;
  depth: number;
  kind: InvestigationKind;
  readings: InvestigationReading[];
}

export type CharacteristicParameter = "undrainedStrength" | "frictionAngle";

export type ParameterBasis = "declared" | "derived";

export interface CharacteristicBasis {
  id: string;
  layerId: string;
  parameter: CharacteristicParameter;
  basis: ParameterBasis;
}

export type ApproachChoice = "da1Str" | "da1Geo" | "da2" | "da2Star" | "da3" | "geo3";

export const parseEn1997Artifact: NormWireReader<En1997Artifact> = normWireObject<En1997Artifact>({ structureId: normWireRequired(normWireString), geotechnicalCategory: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), designSituation: normWireRequired(normWireRef(() => parseSituationChoice)), designApproach: normWireRequired(normWireRef(() => parseApproachChoice)), annex: normWireRequired(normWireLiteral("En", "De")), groundwaterLevel: normWireRequired(normWireNumber), investigationDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), layers: normWireRequired(normWireArray(normWireRef(() => parseSoilLayer))), footings: normWireRequired(normWireArray(normWireRef(() => parseSpreadFoundation))), piles: normWireRequired(normWireArray(normWireRef(() => parsePile))), retainingWalls: normWireRequired(normWireArray(normWireRef(() => parseRetainingWall))), slopes: normWireRequired(normWireArray(normWireRef(() => parseSlope))), upliftCases: normWireRequired(normWireArray(normWireRef(() => parseUpliftCase))), anchors: normWireRequired(normWireArray(normWireRef(() => parseAnchor))), embeddedWalls: normWireRequired(normWireArray(normWireRef(() => parseEmbeddedWall))), pileGroups: normWireRequired(normWireArray(normWireRef(() => parsePileGroup))), labTests: normWireRequired(normWireArray(normWireRef(() => parseLabTest))), layerWaters: normWireRequired(normWireArray(normWireRef(() => parseLayerWater))), placements: normWireRequired(normWireArray(normWireRef(() => parsePlacement))), cases: normWireRequired(normWireArray(normWireRef(() => parseCaseRow))), investigations: normWireRequired(normWireArray(normWireRef(() => parseInvestigation))), characteristicBases: normWireRequired(normWireArray(normWireRef(() => parseCharacteristicBasis))) });
export const parseSoilType: NormWireReader<SoilType> = normWireLiteral("sand", "gravel", "clay", "silt", "fill");
export const parseSoilLayer: NormWireReader<SoilLayer> = normWireObject<SoilLayer>({ id: normWireRequired(normWireString), soilType: normWireRequired(normWireRef(() => parseSoilType)), depthTop: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), depthBottom: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), gamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), gammaPrime: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), phiPrimeDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), cohesionEffective: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cohesionUndrained: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), oedometricModulus: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), poissonRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":0.5})), cptQc: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sptN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cptNkt: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseSpreadFoundation: NormWireReader<SpreadFoundation> = normWireObject<SpreadFoundation>({ id: normWireRequired(normWireString), width: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseInclinationDeg: normWireRequired(normWireNumber), settlementLimit: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), baseInterfaceFrictionDeg: normWireOptional(normWireNullable(normWireNumber)), baseInterfaceReference: normWireOptional(normWireNullable(normWireString)), loadCases: normWireRequired(normWireArray(normWireRef(() => parseFoundationLoadCase))) });
export const parsePileType: NormWireReader<PileType> = normWireLiteral("bored", "driven", "cfa");
export const parsePileVariableAction: NormWireReader<PileVariableAction> = normWireObject<PileVariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), compression: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tension: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parsePile: NormWireReader<Pile> = normWireObject<Pile>({ id: normWireRequired(normWireString), pileType: normWireRequired(normWireRef(() => parsePileType)), diameter: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), count: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), alphaS: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), unitShaftResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), unitBaseResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionPermanent: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tensionPermanent: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), variableActions: normWireRequired(normWireArray(normWireRef(() => parsePileVariableAction))), bendingStiffnessEi: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), horizontalSubgradeModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralHeadLoad: normWireRequired(normWireNumber), elasticModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), settlingThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), negativeFrictionBeta: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicTestCount: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicResistanceMean: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicResistanceMin: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), hammerWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dropHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), setPerBlow: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), elasticCompression: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), hammerEfficiency: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteClass: normWireRequired(normWireRef(() => parsePileConcreteClass)), testProfiles: normWireRequired(normWireArray(normWireRef(() => parsePileTestProfile))), shaftMobilisationSettlement: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parsePileConcreteClass: NormWireReader<PileConcreteClass> = normWireLiteral("notGiven", "c1215", "c1620", "c2025", "c2530", "c3037", "c3545", "c4050", "c4555", "c5060");
export const parseEarthPressureMode: NormWireReader<EarthPressureMode> = normWireLiteral("active", "atRest", "increasedActive");
export const parseWallMovement: NormWireReader<WallMovement> = normWireLiteral("free", "rigid", "propped");
export const parseRetainingWall: NormWireReader<RetainingWall> = normWireObject<RetainingWall>({ id: normWireRequired(normWireString), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseWidth: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), stemThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), backfillPhiDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), backfillGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), wallFrictionDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), earthPressureMode: normWireRequired(normWireRef(() => parseEarthPressureMode)), wallMovement: normWireRequired(normWireRef(() => parseWallMovement)), ocr: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), surcharge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), verticalPermanent: normWireRequired(normWireNumber), horizontalPermanent: normWireRequired(normWireNumber), seismicKh: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), seismicKv: normWireRequired(normWireNumber), reinforcementSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), reinforcementWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), reinforcementFriction: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), backfillSlopeDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backBatterDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":45}))), baseFrictionDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backfillSaturatedGamma: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))), weightArm: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
export const parseSlope: NormWireReader<Slope> = normWireObject<Slope>({ id: normWireRequired(normWireString), angleDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), governingLayerId: normWireRequired(normWireString), circleCentreX: normWireRequired(normWireNumber), circleCentreZ: normWireRequired(normWireNumber), circleRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), width: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), crestLoad: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
export const parseUpliftVariableAction: NormWireReader<UpliftVariableAction> = normWireObject<UpliftVariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), destabilizing: normWireRequired(normWireNumber) });
export const parseUpliftCase: NormWireReader<UpliftCase> = normWireObject<UpliftCase>({ id: normWireRequired(normWireString), permanentStabilizing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), permanentDestabilizing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), variableActions: normWireRequired(normWireArray(normWireRef(() => parseUpliftVariableAction))), porePressure: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), totalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseTendonType: NormWireReader<TendonType> = normWireLiteral("strand", "bar");
export const parseAnchor: NormWireReader<Anchor> = normWireObject<Anchor>({ id: normWireRequired(normWireString), wallId: normWireRequired(normWireString), tendon: normWireRequired(normWireRef(() => parseTendonType)), headDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), inclinationDeg: normWireRequired(normWireNumber), freeLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fixedLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fixedDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bondStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tendonYieldForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), minFreeLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), testFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tests: normWireRequired(normWireArray(normWireRef(() => parseAnchorTest))), spacing: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parseEmbeddedWallKind: NormWireReader<EmbeddedWallKind> = normWireLiteral("freeEarth", "cantilever");
export const parseEmbeddedWall: NormWireReader<EmbeddedWall> = normWireObject<EmbeddedWall>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseEmbeddedWallKind)), retainedHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), propDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), backfillGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), phiDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), deltaActiveDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), deltaPassiveDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), surcharge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), undrainedStrength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), passiveMobilisation: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"maximum":1,"exclusiveMinimum":0}))) });
export const parsePileGroup: NormWireReader<PileGroup> = normWireObject<PileGroup>({ id: normWireRequired(normWireString), pileId: normWireRequired(normWireString), rows: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), columns: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), spacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), capVertical: normWireRequired(normWireNumber), capMomentX: normWireRequired(normWireNumber), capMomentY: normWireRequired(normWireNumber), singleResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shaftCohesionSum: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseCohesion: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), blockBearingFactor: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parseLabTestKind: NormWireReader<LabTestKind> = normWireLiteral("oedometer", "triaxial", "directShear");
export const parseLabTest: NormWireReader<LabTest> = normWireObject<LabTest>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseLabTestKind)), voidRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), preloadStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), drainageHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), consolidationTime: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), swellingIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stressIncrement: normWireRequired(normWireNumber), secondaryCompressionIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), points: normWireRequired(normWireArray(normWireRef(() => parseLabPoint))) });
export const parseLayerWater: NormWireReader<LayerWater> = normWireObject<LayerWater>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), piezometricDepth: normWireRequired(normWireNumber), permeability: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), headDifference: normWireRequired(normWireNumber), flowLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellWaterDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), influenceRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellCapacity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parsePlacement: NormWireReader<Placement> = normWireObject<Placement>({ id: normWireRequired(normWireString), x: normWireRequired(normWireNumber), y: normWireRequired(normWireNumber), z: normWireRequired(normWireNumber), yaw: normWireRequired(normWireNumber) });
export const parseCaseRow: NormWireReader<CaseRow> = normWireObject<CaseRow>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), entryId: normWireRequired(normWireString), numbers: normWireRequired(normWireArray(normWireRef(() => parseCaseNumber))), texts: normWireRequired(normWireArray(normWireRef(() => parseCaseText))) });
export const parseCaseNumber: NormWireReader<CaseNumber> = normWireObject<CaseNumber>({ id: normWireRequired(normWireString), value: normWireRequired(normWireNumber) });
export const parseCaseText: NormWireReader<CaseText> = normWireObject<CaseText>({ id: normWireRequired(normWireString), value: normWireRequired(normWireString) });
export const parseLabPoint: NormWireReader<LabPoint> = normWireObject<LabPoint>({ id: normWireRequired(normWireString), normalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearStress: normWireRequired(normWireNumber) });
export const parseAnchorTest: NormWireReader<AnchorTest> = normWireObject<AnchorTest>({ id: normWireRequired(normWireString), pullOutResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parsePileTestProfile: NormWireReader<PileTestProfile> = normWireObject<PileTestProfile>({ id: normWireRequired(normWireString), shaftResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseSituationChoice: NormWireReader<SituationChoice> = normWireLiteral("persistent", "transient", "accidental");
export const parseVariableActionCategory: NormWireReader<VariableActionCategory> = normWireLiteral("residential", "office", "congregation", "retail", "storage", "trafficLight", "trafficHeavy", "roof", "snow", "snowHigh", "wind", "temperature", "roadTraffic", "footbridgeCrowd", "railTraffic", "windBridge", "temperatureBridge", "other");
export const parseVariableAction: NormWireReader<VariableAction> = normWireObject<VariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), vertical: normWireRequired(normWireNumber), horizontal: normWireRequired(normWireNumber), moment: normWireRequired(normWireNumber), horizontalLengthwise: normWireOptional(normWireNullable(normWireNumber)), momentLengthwise: normWireOptional(normWireNullable(normWireNumber)) });
export const parsePrecautionConclusion: NormWireReader<PrecautionConclusion> = normWireLiteral("adequate", "inadequate");
export const parseFoundationLoadCase: NormWireReader<FoundationLoadCase> = normWireObject<FoundationLoadCase>({ id: normWireRequired(normWireString), designSituation: normWireRequired(normWireRef(() => parseSituationChoice)), verticalPermanent: normWireRequired(normWireNumber), horizontalPermanent: normWireRequired(normWireNumber), momentPermanent: normWireRequired(normWireNumber), variableActions: normWireRequired(normWireArray(normWireRef(() => parseVariableAction))), precautionReference: normWireOptional(normWireNullable(normWireString)), precautionAssessment: normWireOptional(normWireNullable(normWireString)), precautionConclusion: normWireOptional(normWireNullable(normWireRef(() => parsePrecautionConclusion))), horizontalPermanentLengthwise: normWireOptional(normWireNullable(normWireNumber)), momentPermanentLengthwise: normWireOptional(normWireNullable(normWireNumber)) });
export const parseInvestigationKind: NormWireReader<InvestigationKind> = normWireLiteral("borehole", "cpt", "spt");
export const parseInvestigationReading: NormWireReader<InvestigationReading> = normWireObject<InvestigationReading>({ id: normWireRequired(normWireString), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), measurement: normWireRequired(normWireNumber) });
export const parseInvestigation: NormWireReader<Investigation> = normWireObject<Investigation>({ id: normWireRequired(normWireString), positionX: normWireRequired(normWireNumber), positionY: normWireRequired(normWireNumber), groundLevel: normWireRequired(normWireNumber), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), kind: normWireRequired(normWireRef(() => parseInvestigationKind)), readings: normWireRequired(normWireArray(normWireRef(() => parseInvestigationReading))) });
export const parseCharacteristicParameter: NormWireReader<CharacteristicParameter> = normWireLiteral("undrainedStrength", "frictionAngle");
export const parseParameterBasis: NormWireReader<ParameterBasis> = normWireLiteral("declared", "derived");
export const parseCharacteristicBasis: NormWireReader<CharacteristicBasis> = normWireObject<CharacteristicBasis>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), parameter: normWireRequired(normWireRef(() => parseCharacteristicParameter)), basis: normWireRequired(normWireRef(() => parseParameterBasis)) });
export const parseApproachChoice: NormWireReader<ApproachChoice> = normWireLiteral("da1Str", "da1Geo", "da2", "da2Star", "da3", "geo3");
