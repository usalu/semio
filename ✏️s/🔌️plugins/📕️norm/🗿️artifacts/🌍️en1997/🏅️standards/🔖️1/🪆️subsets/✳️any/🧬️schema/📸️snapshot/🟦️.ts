/** 📸️ `En1997Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRef, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface En1997Snapshot {
  /** @state artifact */
  structureId: string;
  /** @state artifact */
  geotechnicalCategory: number;
  /** @state artifact */
  designSituation: SituationChoice;
  /** @state artifact */
  designApproach: ApproachChoice;
  /** @state artifact */
  annex: En1997AnnexChoice;
  /** @state artifact */
  groundwaterLevel: number;
  /** @state artifact */
  investigationDepth: number;
  /** @state artifact */
  layers: En1997SoilLayer[];
  /** @state artifact */
  footings: En1997SpreadFoundation[];
  /** @state artifact */
  piles: En1997Pile[];
  /** @state artifact */
  retainingWalls: En1997RetainingWall[];
  /** @state artifact */
  slopes: En1997Slope[];
  /** @state artifact */
  upliftCases: En1997UpliftCase[];
  /** @state artifact */
  anchors: En1997Anchor[];
  /** @state artifact */
  embeddedWalls: En1997EmbeddedWall[];
  /** @state artifact */
  pileGroups: En1997PileGroup[];
  /** @state artifact */
  labTests: En1997LabTest[];
  /** @state artifact */
  layerWaters: En1997LayerWater[];
  /** @state artifact */
  placements: En1997Placement[];
  /** @state artifact */
  cases: En1997CaseRow[];
  /** @state artifact */
  investigations: En1997Investigation[];
  /** @state artifact */
  characteristicBases: En1997CharacteristicBasis[];
}

export type ApproachChoice = "da1Str" | "da1Geo" | "da2" | "da2Star" | "da3" | "geo3";

export interface En1997SpreadFoundation {
  id: string;
  width: number;
  length: number;
  embedment: number;
  baseInclinationDeg: number;
  settlementLimit: number;
  baseInterfaceFrictionDeg?: number | null;
  baseInterfaceReference?: string | null;
  loadCases: En1997FoundationLoadCase[];
}

export type SoilType = "sand" | "gravel" | "clay" | "silt" | "fill";

export interface En1997SoilLayer {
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

export type En1997AnnexChoice = "En" | "De";

export type PileType = "bored" | "driven" | "cfa";

export interface En1997PileVariableAction {
  id: string;
  category: VariableActionCategory;
  compression: number;
  tension: number;
}

export interface En1997Pile {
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
  variableActions: En1997PileVariableAction[];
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
  testProfiles: En1997PileTestProfile[];
  shaftMobilisationSettlement?: number | null;
}

export type PileConcreteClass = "notGiven" | "c1215" | "c1620" | "c2025" | "c2530" | "c3037" | "c3545" | "c4050" | "c4555" | "c5060";

export type SituationChoice = "persistent" | "transient" | "accidental";

export type VariableActionCategory = "residential" | "office" | "congregation" | "retail" | "storage" | "trafficLight" | "trafficHeavy" | "roof" | "snow" | "snowHigh" | "wind" | "temperature" | "roadTraffic" | "footbridgeCrowd" | "railTraffic" | "windBridge" | "temperatureBridge" | "other";

export interface En1997VariableAction {
  id: string;
  category: VariableActionCategory;
  vertical: number;
  horizontal: number;
  moment: number;
  horizontalLengthwise?: number | null;
  momentLengthwise?: number | null;
}

export type PrecautionConclusion = "adequate" | "inadequate";

export interface En1997FoundationLoadCase {
  id: string;
  designSituation: SituationChoice;
  verticalPermanent: number;
  horizontalPermanent: number;
  momentPermanent: number;
  variableActions: En1997VariableAction[];
  precautionReference?: string | null;
  precautionAssessment?: string | null;
  precautionConclusion?: PrecautionConclusion | null;
  horizontalPermanentLengthwise?: number | null;
  momentPermanentLengthwise?: number | null;
}

export interface En1997PileTestProfile {
  id: string;
  shaftResistance: number;
  baseResistance: number;
}

export type EarthPressureMode = "active" | "atRest" | "increasedActive";

export type WallMovement = "free" | "rigid" | "propped";

export interface En1997RetainingWall {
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

export interface En1997Slope {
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

export interface En1997UpliftVariableAction {
  id: string;
  category: VariableActionCategory;
  destabilizing: number;
}

export interface En1997UpliftCase {
  id: string;
  permanentStabilizing: number;
  permanentDestabilizing: number;
  variableActions: En1997UpliftVariableAction[];
  porePressure: number;
  totalStress: number;
}

export interface En1997AnchorTest {
  id: string;
  pullOutResistance: number;
}

export type TendonType = "strand" | "bar";

export interface En1997Anchor {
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
  tests: En1997AnchorTest[];
  spacing?: number | null;
}

export type EmbeddedWallKind = "freeEarth" | "cantilever";

export interface En1997EmbeddedWall {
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

export interface En1997PileGroup {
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

export interface En1997LabPoint {
  id: string;
  normalStress: number;
  shearStress: number;
}

export type LabTestKind = "oedometer" | "triaxial" | "directShear";

export interface En1997LabTest {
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
  points: En1997LabPoint[];
}

export interface En1997LayerWater {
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

export interface En1997Placement {
  id: string;
  x: number;
  y: number;
  z: number;
  yaw: number;
}

export interface En1997CaseNumber {
  id: string;
  value: number;
}

export interface En1997CaseText {
  id: string;
  value: string;
}

export interface En1997CaseRow {
  id: string;
  labelEn: string;
  labelDe: string;
  entryId: string;
  numbers: En1997CaseNumber[];
  texts: En1997CaseText[];
}

export type InvestigationKind = "borehole" | "cpt" | "spt";

export interface En1997InvestigationReading {
  id: string;
  depth: number;
  measurement: number;
}

export interface En1997Investigation {
  id: string;
  positionX: number;
  positionY: number;
  groundLevel: number;
  depth: number;
  kind: InvestigationKind;
  readings: En1997InvestigationReading[];
}

export type CharacteristicParameter = "undrainedStrength" | "frictionAngle";

export type ParameterBasis = "declared" | "derived";

export interface En1997CharacteristicBasis {
  id: string;
  layerId: string;
  parameter: CharacteristicParameter;
  basis: ParameterBasis;
}

export const parseEn1997Snapshot: NormWireReader<En1997Snapshot> = normWireObject<En1997Snapshot>({ structureId: normWireRequired(normWireString), geotechnicalCategory: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), designSituation: normWireRequired(normWireRef(() => parseSituationChoice)), designApproach: normWireRequired(normWireRef(() => parseApproachChoice)), annex: normWireRequired(normWireRef(() => parseEn1997AnnexChoice)), groundwaterLevel: normWireRequired(normWireNumber), investigationDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), layers: normWireRequired(normWireArray(normWireRef(() => parseEn1997SoilLayer))), footings: normWireRequired(normWireArray(normWireRef(() => parseEn1997SpreadFoundation))), piles: normWireRequired(normWireArray(normWireRef(() => parseEn1997Pile))), retainingWalls: normWireRequired(normWireArray(normWireRef(() => parseEn1997RetainingWall))), slopes: normWireRequired(normWireArray(normWireRef(() => parseEn1997Slope))), upliftCases: normWireRequired(normWireArray(normWireRef(() => parseEn1997UpliftCase))), anchors: normWireRequired(normWireArray(normWireRef(() => parseEn1997Anchor))), embeddedWalls: normWireRequired(normWireArray(normWireRef(() => parseEn1997EmbeddedWall))), pileGroups: normWireRequired(normWireArray(normWireRef(() => parseEn1997PileGroup))), labTests: normWireRequired(normWireArray(normWireRef(() => parseEn1997LabTest))), layerWaters: normWireRequired(normWireArray(normWireRef(() => parseEn1997LayerWater))), placements: normWireRequired(normWireArray(normWireRef(() => parseEn1997Placement))), cases: normWireRequired(normWireArray(normWireRef(() => parseEn1997CaseRow))), investigations: normWireRequired(normWireArray(normWireRef(() => parseEn1997Investigation))), characteristicBases: normWireRequired(normWireArray(normWireRef(() => parseEn1997CharacteristicBasis))) });
export const parseApproachChoice: NormWireReader<ApproachChoice> = normWireLiteral("da1Str", "da1Geo", "da2", "da2Star", "da3", "geo3");
export const parseEn1997SpreadFoundation: NormWireReader<En1997SpreadFoundation> = normWireObject<En1997SpreadFoundation>({ id: normWireRequired(normWireString), width: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseInclinationDeg: normWireRequired(normWireNumber), settlementLimit: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), baseInterfaceFrictionDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), baseInterfaceReference: normWireOptional(normWireNullable(normWireString)), loadCases: normWireRequired(normWireArray(normWireRef(() => parseEn1997FoundationLoadCase))) });
export const parseSoilType: NormWireReader<SoilType> = normWireLiteral("sand", "gravel", "clay", "silt", "fill");
export const parseEn1997SoilLayer: NormWireReader<En1997SoilLayer> = normWireObject<En1997SoilLayer>({ id: normWireRequired(normWireString), soilType: normWireRequired(normWireRef(() => parseSoilType)), depthTop: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), depthBottom: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), gamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), gammaPrime: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), phiPrimeDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), cohesionEffective: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cohesionUndrained: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), oedometricModulus: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), poissonRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":0.5})), cptQc: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sptN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cptNkt: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEn1997AnnexChoice: NormWireReader<En1997AnnexChoice> = normWireLiteral("En", "De");
export const parsePileType: NormWireReader<PileType> = normWireLiteral("bored", "driven", "cfa");
export const parseEn1997PileVariableAction: NormWireReader<En1997PileVariableAction> = normWireObject<En1997PileVariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), compression: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tension: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEn1997Pile: NormWireReader<En1997Pile> = normWireObject<En1997Pile>({ id: normWireRequired(normWireString), pileType: normWireRequired(normWireRef(() => parsePileType)), diameter: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), count: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), alphaS: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), unitShaftResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), unitBaseResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionPermanent: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tensionPermanent: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), variableActions: normWireRequired(normWireArray(normWireRef(() => parseEn1997PileVariableAction))), bendingStiffnessEi: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), horizontalSubgradeModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralHeadLoad: normWireRequired(normWireNumber), elasticModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), settlingThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), negativeFrictionBeta: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicTestCount: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicResistanceMean: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicResistanceMin: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), hammerWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dropHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), setPerBlow: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), elasticCompression: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), hammerEfficiency: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteClass: normWireRequired(normWireRef(() => parsePileConcreteClass)), testProfiles: normWireRequired(normWireArray(normWireRef(() => parseEn1997PileTestProfile))), shaftMobilisationSettlement: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parsePileConcreteClass: NormWireReader<PileConcreteClass> = normWireLiteral("notGiven", "c1215", "c1620", "c2025", "c2530", "c3037", "c3545", "c4050", "c4555", "c5060");
export const parseSituationChoice: NormWireReader<SituationChoice> = normWireLiteral("persistent", "transient", "accidental");
export const parseVariableActionCategory: NormWireReader<VariableActionCategory> = normWireLiteral("residential", "office", "congregation", "retail", "storage", "trafficLight", "trafficHeavy", "roof", "snow", "snowHigh", "wind", "temperature", "roadTraffic", "footbridgeCrowd", "railTraffic", "windBridge", "temperatureBridge", "other");
export const parseEn1997VariableAction: NormWireReader<En1997VariableAction> = normWireObject<En1997VariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), vertical: normWireRequired(normWireNumber), horizontal: normWireRequired(normWireNumber), moment: normWireRequired(normWireNumber), horizontalLengthwise: normWireOptional(normWireNullable(normWireNumber)), momentLengthwise: normWireOptional(normWireNullable(normWireNumber)) });
export const parsePrecautionConclusion: NormWireReader<PrecautionConclusion> = normWireLiteral("adequate", "inadequate");
export const parseEn1997FoundationLoadCase: NormWireReader<En1997FoundationLoadCase> = normWireObject<En1997FoundationLoadCase>({ id: normWireRequired(normWireString), designSituation: normWireRequired(normWireRef(() => parseSituationChoice)), verticalPermanent: normWireRequired(normWireNumber), horizontalPermanent: normWireRequired(normWireNumber), momentPermanent: normWireRequired(normWireNumber), variableActions: normWireRequired(normWireArray(normWireRef(() => parseEn1997VariableAction))), precautionReference: normWireOptional(normWireNullable(normWireString)), precautionAssessment: normWireOptional(normWireNullable(normWireString)), precautionConclusion: normWireOptional(normWireNullable(normWireRef(() => parsePrecautionConclusion))), horizontalPermanentLengthwise: normWireOptional(normWireNullable(normWireNumber)), momentPermanentLengthwise: normWireOptional(normWireNullable(normWireNumber)) });
export const parseEn1997PileTestProfile: NormWireReader<En1997PileTestProfile> = normWireObject<En1997PileTestProfile>({ id: normWireRequired(normWireString), shaftResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEarthPressureMode: NormWireReader<EarthPressureMode> = normWireLiteral("active", "atRest", "increasedActive");
export const parseWallMovement: NormWireReader<WallMovement> = normWireLiteral("free", "rigid", "propped");
export const parseEn1997RetainingWall: NormWireReader<En1997RetainingWall> = normWireObject<En1997RetainingWall>({ id: normWireRequired(normWireString), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseWidth: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), stemThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), backfillPhiDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), backfillGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), wallFrictionDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), earthPressureMode: normWireRequired(normWireRef(() => parseEarthPressureMode)), wallMovement: normWireRequired(normWireRef(() => parseWallMovement)), ocr: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), surcharge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), verticalPermanent: normWireRequired(normWireNumber), horizontalPermanent: normWireRequired(normWireNumber), seismicKh: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), seismicKv: normWireRequired(normWireNumber), reinforcementSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), reinforcementWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), reinforcementFriction: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), backfillSlopeDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backBatterDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":45}))), baseFrictionDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), backfillSaturatedGamma: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))), weightArm: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
export const parseEn1997Slope: NormWireReader<En1997Slope> = normWireObject<En1997Slope>({ id: normWireRequired(normWireString), angleDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), governingLayerId: normWireRequired(normWireString), circleCentreX: normWireRequired(normWireNumber), circleCentreZ: normWireRequired(normWireNumber), circleRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), width: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), crestLoad: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0}))) });
export const parseEn1997UpliftVariableAction: NormWireReader<En1997UpliftVariableAction> = normWireObject<En1997UpliftVariableAction>({ id: normWireRequired(normWireString), category: normWireRequired(normWireRef(() => parseVariableActionCategory)), destabilizing: normWireRequired(normWireNumber) });
export const parseEn1997UpliftCase: NormWireReader<En1997UpliftCase> = normWireObject<En1997UpliftCase>({ id: normWireRequired(normWireString), permanentStabilizing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), permanentDestabilizing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), variableActions: normWireRequired(normWireArray(normWireRef(() => parseEn1997UpliftVariableAction))), porePressure: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), totalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEn1997AnchorTest: NormWireReader<En1997AnchorTest> = normWireObject<En1997AnchorTest>({ id: normWireRequired(normWireString), pullOutResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseTendonType: NormWireReader<TendonType> = normWireLiteral("strand", "bar");
export const parseEn1997Anchor: NormWireReader<En1997Anchor> = normWireObject<En1997Anchor>({ id: normWireRequired(normWireString), wallId: normWireRequired(normWireString), tendon: normWireRequired(normWireRef(() => parseTendonType)), headDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), inclinationDeg: normWireRequired(normWireNumber), freeLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fixedLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fixedDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bondStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tendonYieldForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), minFreeLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), testFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tests: normWireRequired(normWireArray(normWireRef(() => parseEn1997AnchorTest))), spacing: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parseEmbeddedWallKind: NormWireReader<EmbeddedWallKind> = normWireLiteral("freeEarth", "cantilever");
export const parseEn1997EmbeddedWall: NormWireReader<En1997EmbeddedWall> = normWireObject<En1997EmbeddedWall>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseEmbeddedWallKind)), retainedHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), embedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), propDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), backfillGamma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), phiDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), deltaActiveDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), deltaPassiveDeg: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":90})), surcharge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), undrainedStrength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), passiveMobilisation: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"maximum":1,"exclusiveMinimum":0}))) });
export const parseEn1997PileGroup: NormWireReader<En1997PileGroup> = normWireObject<En1997PileGroup>({ id: normWireRequired(normWireString), pileId: normWireRequired(normWireString), rows: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), columns: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), spacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), capVertical: normWireRequired(normWireNumber), capMomentX: normWireRequired(normWireNumber), capMomentY: normWireRequired(normWireNumber), singleResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shaftCohesionSum: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseCohesion: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), blockBearingFactor: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
export const parseEn1997LabPoint: NormWireReader<En1997LabPoint> = normWireObject<En1997LabPoint>({ id: normWireRequired(normWireString), normalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearStress: normWireRequired(normWireNumber) });
export const parseLabTestKind: NormWireReader<LabTestKind> = normWireLiteral("oedometer", "triaxial", "directShear");
export const parseEn1997LabTest: NormWireReader<En1997LabTest> = normWireObject<En1997LabTest>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseLabTestKind)), voidRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), preloadStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), drainageHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), consolidationTime: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), swellingIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stressIncrement: normWireRequired(normWireNumber), secondaryCompressionIndex: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), points: normWireRequired(normWireArray(normWireRef(() => parseEn1997LabPoint))) });
export const parseEn1997LayerWater: NormWireReader<En1997LayerWater> = normWireObject<En1997LayerWater>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), piezometricDepth: normWireRequired(normWireNumber), permeability: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), headDifference: normWireRequired(normWireNumber), flowLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellWaterDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), influenceRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wellCapacity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEn1997Placement: NormWireReader<En1997Placement> = normWireObject<En1997Placement>({ id: normWireRequired(normWireString), x: normWireRequired(normWireNumber), y: normWireRequired(normWireNumber), z: normWireRequired(normWireNumber), yaw: normWireRequired(normWireNumber) });
export const parseEn1997CaseNumber: NormWireReader<En1997CaseNumber> = normWireObject<En1997CaseNumber>({ id: normWireRequired(normWireString), value: normWireRequired(normWireNumber) });
export const parseEn1997CaseText: NormWireReader<En1997CaseText> = normWireObject<En1997CaseText>({ id: normWireRequired(normWireString), value: normWireRequired(normWireString) });
export const parseEn1997CaseRow: NormWireReader<En1997CaseRow> = normWireObject<En1997CaseRow>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), entryId: normWireRequired(normWireString), numbers: normWireRequired(normWireArray(normWireRef(() => parseEn1997CaseNumber))), texts: normWireRequired(normWireArray(normWireRef(() => parseEn1997CaseText))) });
export const parseInvestigationKind: NormWireReader<InvestigationKind> = normWireLiteral("borehole", "cpt", "spt");
export const parseEn1997InvestigationReading: NormWireReader<En1997InvestigationReading> = normWireObject<En1997InvestigationReading>({ id: normWireRequired(normWireString), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), measurement: normWireRequired(normWireNumber) });
export const parseEn1997Investigation: NormWireReader<En1997Investigation> = normWireObject<En1997Investigation>({ id: normWireRequired(normWireString), positionX: normWireRequired(normWireNumber), positionY: normWireRequired(normWireNumber), groundLevel: normWireRequired(normWireNumber), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), kind: normWireRequired(normWireRef(() => parseInvestigationKind)), readings: normWireRequired(normWireArray(normWireRef(() => parseEn1997InvestigationReading))) });
export const parseCharacteristicParameter: NormWireReader<CharacteristicParameter> = normWireLiteral("undrainedStrength", "frictionAngle");
export const parseParameterBasis: NormWireReader<ParameterBasis> = normWireLiteral("declared", "derived");
export const parseEn1997CharacteristicBasis: NormWireReader<En1997CharacteristicBasis> = normWireObject<En1997CharacteristicBasis>({ id: normWireRequired(normWireString), layerId: normWireRequired(normWireString), parameter: normWireRequired(normWireRef(() => parseCharacteristicParameter)), basis: normWireRequired(normWireRef(() => parseParameterBasis)) });
