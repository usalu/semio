/** 📸️ `En1993Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireInteger, normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRef, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface En1993Snapshot {
  /** @state artifact */
  annex: "En" | "De";
  /** @state artifact */
  materials: SteelMaterial[];
  /** @state artifact */
  sections: SteelSection[];
  /** @state artifact */
  members: SteelMember[];
  /** @state artifact */
  loadCases: LoadCase[];
  /** @state artifact */
  memberActions: MemberAction[];
  /** @state artifact */
  joints: SteelJoint[];
  /** @state artifact */
  fatigueDetails: FatigueDetail[];
  /** @state artifact */
  fireExposures: FireExposure[];
  /** @state artifact */
  coldFormedMembers: ColdFormedMember[];
  /** @state artifact */
  platedPanels: PlatedPanel[];
  /** @state artifact */
  siloShells: SiloShell[];
  /** @state artifact */
  tensionComponents: TensionComponent[];
  /** @state artifact */
  bridgeFatigue: BridgeFatigue[];
  /** @state artifact */
  towerLegs: TowerLeg[];
  /** @state artifact */
  piles: SteelPile[];
  /** @state artifact */
  craneRunways: CraneRunway[];
  /** @state artifact */
  storeys: Storey[];
  /** @state artifact */
  restraints: Restraint[];
  /** @state artifact */
  builtUpMembers: BuiltUpMember[];
  /** @state artifact */
  weldGroups: WeldGroup[];
  /** @state artifact */
  parametricSections: ParametricSection[];
  /** @state artifact */
  hollowJoints: HollowJoint[];
  /** @state artifact */
  jointRows: JointRow[];
  /** @state artifact */
  frameNodes: FrameNode[];
  /** @state artifact */
  frameBars: FrameBar[];
  /** @state artifact */
  placements: Placement[];
  /** @state artifact */
  jointPlates: JointPlate[];
  /** @state artifact */
  foundationBlocks: FoundationBlock[];
  /** @state artifact */
  reliabilityClass: "RC1" | "RC2" | "RC3";
  /** @state artifact */
  frameActions: FrameAction[];
  /** @state artifact */
  frameMemberBases: FrameMemberBasis[];
  /** @state artifact */
  fatigueStresses: FatigueStress[];
  /** @state artifact */
  bucklingLengths: BucklingLength[];
  /** @state artifact */
  formingGains: FormingGain[];
  /** @state artifact */
  materialDuctility: MaterialDuctility[];
  /** @state artifact */
  fastenedJoints: FastenedJoint[];
  /** @state artifact */
  cases: CaseRow[];
}

export interface CaseNumber {
  id: string;
  value: number;
}

export interface CaseText {
  id: string;
  value: string;
}

export interface CaseRow {
  id: string;
  labelEn: string;
  labelDe: string;
  entryId: string;
  numbers: CaseNumber[];
  texts: CaseText[];
}

export type MaterialKind = "Carbon" | "Stainless";

export interface SteelMaterial {
  id: string;
  grade: string;
  fy: number;
  fu: number;
  eModulus: number;
  gModulus: number;
  subgrade: string;
  kind: MaterialKind;
  rambergOsgoodN: number;
}

export type SectionKind = "RolledI" | "WeldedI" | "Hss" | "Chs" | "Angle";

export interface SteelSection {
  id: string;
  designation: string;
  kind: SectionKind;
  h: number;
  b: number;
  tw: number;
  tf: number;
  r: number;
  area: number;
  shearAreaY: number;
  shearAreaZ: number;
  iy: number;
  iz: number;
  it: number;
  iw: number;
  wElY: number;
  wElZ: number;
  wPlY: number;
  wPlZ: number;
  areaNet: number;
  fabrication: HollowFabrication;
}

export type WarpingSupport = "Fork" | "Fixed" | "FixedFork" | "Cantilever";

export type SteelMemberType = "Beam" | "Column" | "BeamColumn" | "Brace" | "Tie";

export type LoadApplication = "ShearCenter" | "TopFlange" | "BottomFlange";

export type MomentDiagram = "Linear" | "Uniform" | "Parabolic";

export type AnalysisKind = "Elastic" | "Plastic";

export type StainlessForming = "Unset" | "ColdFormedOpen" | "WeldedOpen" | "Hollow";

export type TorsionLoad = "Point" | "Udl";

export interface SteelMember {
  id: string;
  label: string;
  memberType: SteelMemberType;
  sectionId: string;
  materialId: string;
  length: number;
  bucklingLengthY: number;
  bucklingLengthZ: number;
  ltbLength: number;
  ltbRestraintSpacing: number;
  loadApplication: LoadApplication;
  endMomentRatioPsi: number;
  momentDiagram: MomentDiagram;
  deflectionLimitRatio: number;
  analysis: AnalysisKind;
  stainlessForming: StainlessForming;
  designTemperature: number;
  toughnessStressRatio: number;
  radiationShift: number;
  stressShift: number;
  marginShift: number;
  strainRateShift: number;
  coldFormingRadius: number;
  webMaterialId: string;
  torsionLoad: TorsionLoad;
  torquePosition: number;
  warpingSupport: WarpingSupport;
}

export type ActionKind = "Permanent" | "Imposed" | "Wind" | "Snow" | "Accidental";

export interface LoadCase {
  id: string;
  name: string;
  kind: ActionKind;
  category: string;
}

export interface DesignAction {
  n: number;
  vy: number;
  vz: number;
  my: number;
  mz: number;
  t: number;
}

export interface MemberAction {
  id: string;
  memberId: string;
  loadCaseId: string;
  action: DesignAction;
}

export type StiffnessClass = "Unset" | "Rigid" | "SemiRigid" | "Pinned";

export type JointKind = "Bolted" | "Welded" | "EndPlate" | "BasePlate";

export type JointCategory = "A" | "B" | "C";

export interface SteelJoint {
  id: string;
  kind: JointKind;
  memberId: string;
  boltClass: string;
  boltDiameter: number;
  boltRows: number;
  boltsPerRow: number;
  pitch: number;
  gauge: number;
  endDistance: number;
  edgeDistance: number;
  shearPlanes: number;
  plateThickness: number;
  plateFu: number;
  weldThroat: number;
  weldLength: number;
  weldFu: number;
  weldGrade: string;
  actions: JointForceAction[];
  category: JointCategory;
  frictionMu: number;
  preloadForce: number;
  slipFactorKs: number;
  frictionSurfaces: number;
  plateFy: number;
  plateWidth: number;
  boltToWeb: number;
  extensionToFlange: number;
  extensionEdge: number;
  alphaFactor: number;
  boltStressArea: number;
  boltGripLength: number;
  columnFlangeThickness: number;
  columnWebThickness: number;
  columnWebDepth: number;
  columnWebShearArea: number;
  columnRootRadius: number;
  columnFy: number;
  columnWebStress: number;
  beamFlangeThickness: number;
  compressionLever: number;
  momentDemand: number;
  beamMomentResistance: number;
  columnMomentResistance: number;
  beamInertia: number;
  beamSpan: number;
  bracedFrame: number;
  stiffnessRatio: number;
  transformationParameter: number;
  assumedClass: StiffnessClass;
  basePlateLength: number;
  concreteFcd: number;
  concreteModulus: number;
  concreteAreaA0: number;
  concreteAreaA1: number;
  jointCoefficient: number;
  anchorArea: number;
  anchorLength: number;
  baseNormalForce: number;
  baseMoment: number;
  baseLeverLeft: number;
  baseLeverRight: number;
  beamWebThickness: number;
  beamWebFy: number;
  weldForceLongitudinal: number;
  weldForceTransverse: number;
}

export type FatigueMethod = "DamageTolerant" | "SafeLife";

export interface FatigueDetail {
  id: string;
  memberId: string;
  category: number;
  method: FatigueMethod;
  spectrum: FatigueBand[];
  stressHistory: string;
  consequence: FatigueConsequence;
}

export type FireRating = "R30" | "R60" | "R90" | "R120";

export interface FireExposure {
  id: string;
  memberId: string;
  rating: FireRating;
  protectionThickness: number;
  sectionFactor: number;
  mu0: number;
  designTemperature: number;
  protectionConductivity: number;
  protectionDensity: number;
  protectionSpecificHeat: number;
}

export interface ColdFormedMember {
  id: string;
  bBar: number;
  thickness: number;
  kSigma: number;
  psi: number;
  fy: number;
  grossResistance: number;
  actions: ForceAction[];
  flangeWidth: number;
  lipLength: number;
  webHeight: number;
  webSlope: number;
  oppositeFlangeWidth: number;
  springFactor: number;
  cornerRadius: number;
  flangeStress: number;
  shearForce: number;
  supportReaction: number;
  supportLength: number;
  cripplingCategory: number;
  stiffenedSupport: number;
  bendingMoment: number;
  momentResistance: number;
  sheetingStiffness: number;
  requiredRestraintStiffness: number;
  purlinSpan: number;
  purlinLoad: number;
  purlinLateralRatio: number;
}

export type StiffenerShape = "None" | "Flat" | "Tee" | "Angle";

export type PatchLoadType = "Unset" | "Through" | "OneFlangeNearEnd" | "EndFlange";

export interface PlatedPanel {
  id: string;
  a: number;
  b: number;
  thickness: number;
  fy: number;
  kSigma: number;
  actions: ForceAction[];
  stiffenerInertia: number;
  stiffenerArea: number;
  stiffenerEccentricity: number;
  stiffenerAlpha: number;
  compressionStress: number;
  halfWidth: number;
  equivalentSpan: number;
  hogging: number;
  patchType: PatchLoadType;
  patchForce: number;
  patchLength: number;
  patchOffset: number;
  flangeThickness: number;
  flangeWidth: number;
  flangeFy: number;
  longitudinalOffset: number;
  longitudinalInertia: number;
  patchMoment: number;
  patchMomentResistance: number;
  bendingMoment: number;
  plasticMoment: number;
  flangeMoment: number;
  shearForce: number;
  transverseStiffenerInertia: number;
  flangeInducedK: number;
  flangeArea: number;
  stressX: number;
  stressZ: number;
  shearStress: number;
  alphaCr: number;
  corrugationFlat: number;
  corrugationProjection: number;
  corrugationDepth: number;
  webHeight: number;
  stiffenerSpacing: number;
  stiffenerShape: StiffenerShape;
  stiffenerDepth: number;
  stiffenerThickness: number;
  stiffenerFlangeWidth: number;
  stiffenerFlangeThickness: number;
  lateralPressure: number;
  lateralPressureCoefficient: number;
  steelGrade: string;
  steelSubgrade: string;
  designTemperature: number;
}

export type FabricationToleranceClass = "Unset" | "A" | "B" | "C";

export interface SiloShell {
  id: string;
  thickness: number;
  radius: number;
  depth: number;
  k: number;
  gamma: number;
  fy: number;
  length: number;
  fabricationClass: FabricationToleranceClass;
  meridionalStress: number;
  hoopStress: number;
  shellShearStress: number;
  boundaryFactorAxial: number;
  boundaryFactorHoop: number;
  boundaryFactorShear: number;
  wallFriction: number;
  planArea: number;
  planPerimeter: number;
  liquidDensity: number;
  liquidHeight: number;
  courseElevation: number;
  internalPressure: number;
  externalPressure: number;
  temperatureChange: number;
  ringSpacing: number;
  ringArea: number;
  ringInertia: number;
  ringOffset: number;
}

export interface TensionComponent {
  id: string;
  fUk: number;
  fK: number;
  actions: ForceAction[];
  partialFactor: number;
  cableLength: number;
  cableWeight: number;
  cableHorizontalForce: number;
  cableModulus: number;
  cableStress: number;
  cableUnitWeight: number;
  threadFactor: number;
  rodStressArea: number;
  rodFu: number;
  pinDiameter: number;
  pinPlateThickness: number;
  pinGap: number;
  pinOuterThickness: number;
  pinInnerThickness: number;
  pinFup: number;
  pinFyp: number;
  pinPlateFy: number;
}

export interface BridgeFatigue {
  id: string;
  memberId: string;
  lambda: number;
  phi2: number;
  deltaSigmaP: number;
  category: number;
  method: FatigueMethod;
  heavyVehicleWeight: number;
  referenceWeight: number;
  observedTraffic: number;
  designLife: number;
  secondLaneTraffic: number;
  secondLaneWeight: number;
  lambda1: number;
  lambdaMax: number;
  detailId: string;
  plateThickness: number;
  deckThickness: number;
  troughSpacing: number;
  troughWidth: number;
  troughThickness: number;
  crossbeamSpacing: number;
  surfacingThickness: number;
  wheelLoad: number;
  wheelPatch: number;
  consequence: FatigueConsequence;
}

export type LatticeKind = "Unset" | "Leg" | "Diagonal" | "Redundant";

export interface TowerLeg {
  id: string;
  memberId: string;
  forceCoefficient: number;
  dynamicFactor: number;
  actions: ForceAction[];
  latticeKind: LatticeKind;
  slenderness: number;
  diameter: number;
  height: number;
  bendingStiffness: number;
  massPerLength: number;
  strouhal: number;
  logDecrement: number;
  airDensity: number;
  meanWindSpeed: number;
  crossingRate: number;
  designLife: number;
  kFactor: number;
  kwFactor: number;
  lateralForceCoefficient: number;
  permittedAmplitudeRatio: number;
  ringMode: number;
  shellThickness: number;
  guyArea: number;
  guyAngle: number;
  guyLength: number;
}

export type SheetPileEnvironment = "Unset" | "UndisturbedSoil" | "PollutedSoil" | "CompactedFill" | "NonCompactedFill";

export interface SteelPile {
  id: string;
  sectionId: string;
  materialId: string;
  drivingStress: number;
  embeddedLength: number;
  shaftPerimeter: number;
  actions: ForceAction[];
  environment: SheetPileEnvironment;
  designLife: number;
  wallThickness: number;
  interlockBendingFactor: number;
  interlockStiffnessFactor: number;
  sectionModulus: number;
  shearArea: number;
  designMoment: number;
  designShear: number;
  interlockShear: number;
}

export interface CraneRunway {
  id: string;
  memberId: string;
  wheelContactLength: number;
  dispersion: number;
  webThickness: number;
  fy: number;
  phi: number;
  actions: ForceAction[];
  maxWheelLoad: number;
  loadFactor: number;
  railInertia: number;
  railFixed: number;
  flangeEffectiveWidth: number;
  flangeThickness: number;
  wheelEccentricity: number;
  torsionConstant: number;
  longitudinalStress: number;
  railRadius: number;
  railContactWidth: number;
  craneNu: number;
  craneKq: number;
  damageExponent: number;
  stressRange: number;
  detailCategoryStress: number;
  fatiguePhi: number;
}

export interface Storey {
  id: string;
  memberId: string;
  label: string;
  height: number;
  verticalLoad: number;
  horizontalLoad: number;
  drift: number;
  columns: number;
  plasticAnalysis: number;
  buildingHeight: number;
  bracingLoad: number;
  bracingLength: number;
  bracingDeflection: number;
}

export type RestraintSupport = "Fork" | "Fixed";

export type RestraintDistribution = "Uniform" | "Udl" | "Linear";

export interface Restraint {
  id: string;
  memberId: string;
  label: string;
  startSupport: RestraintSupport;
  endSupport: RestraintSupport;
  intermediatePosition: number;
  torsionalSpring: number;
  lateralSpringPosition: number;
  lateralSpringStiffness: number;
  loadHeight: number;
  loadDistribution: RestraintDistribution;
  designMoment: number;
  designAxial: number;
  generalMethod: number;
  hingeToRestraint: number;
}

export type ChordShape = "Unset" | "Channel" | "I" | "Rhs" | "Chs";

export type BuiltUpKind = "Laced" | "Battened" | "Closely";

export interface BuiltUpMember {
  id: string;
  memberId: string;
  label: string;
  kind: BuiltUpKind;
  chordArea: number;
  chordInertia: number;
  chordDistance: number;
  panelSpacing: number;
  planes: number;
  battenInertia: number;
  diagonalArea: number;
  diagonalLength: number;
  designAxial: number;
  designMoment: number;
  backToBack: number;
  minRadius: number;
  chainSpacing: number;
  chordShape: ChordShape;
  chordDepth: number;
  chordWidth: number;
  chordFlangeThickness: number;
  chordWebThickness: number;
}

export type WeldPattern = "Line" | "TwoLines" | "Box";

export interface WeldGroup {
  id: string;
  memberId: string;
  label: string;
  pattern: WeldPattern;
  throat: number;
  width: number;
  depth: number;
  shearForce: number;
  eccentricity: number;
  steelFu: number;
  betaW: number;
}

export type ParametricShape = "WeldedI" | "Rhs" | "Chs" | "Angle";

export interface ParametricSection {
  id: string;
  sectionId: string;
  label: string;
  shape: ParametricShape;
  height: number;
  width: number;
  webThickness: number;
  flangeThickness: number;
  tolerance: number;
}

export interface HollowJoint {
  id: string;
  memberId: string;
  label: string;
  chordWidth: number;
  chordHeight: number;
  chordThickness: number;
  chordFy: number;
  chordStress: number;
  brace1Width: number;
  brace1Height: number;
  brace1Thickness: number;
  brace1Angle: number;
  brace1Force: number;
  brace2Width: number;
  brace2Height: number;
  brace2Thickness: number;
  brace2Angle: number;
  brace2Force: number;
  gap: number;
  braceFy: number;
}

export type JointRowType = "Extended" | "FirstBelow" | "Inner";

export interface JointRow {
  id: string;
  jointId: string;
  label: string;
  rowType: JointRowType;
  lever: number;
  boltToWeb: number;
  edgeDistance: number;
  extensionToFlange: number;
  extensionEdge: number;
  alphaFactor: number;
  pitchToPrevious: number;
  bolts: number;
  boltDiameter: number;
  boltStressArea: number;
  gripLength: number;
  boltClass: string;
  groupWithPrevious: number;
}

export type FrameNodeSupport = "Free" | "Pinned" | "Fixed" | "Roller";

export interface FrameNode {
  id: string;
  label: string;
  x: number;
  z: number;
  support: FrameNodeSupport;
  loadX: number;
  loadZ: number;
}

export type FrameBarRelease = "Rigid" | "Pinned" | "SemiRigid";

export interface FrameBar {
  id: string;
  memberId: string;
  label: string;
  startNodeId: string;
  endNodeId: string;
  releaseStart: FrameBarRelease;
  releaseEnd: FrameBarRelease;
}

export interface Placement {
  id: string;
  x: number;
  y: number;
  z: number;
  yaw: number;
}

export interface JointPlate {
  id: string;
  jointId: string;
  label: string;
  role: string;
  plateHeight: number;
  plateWidth: number;
  plateThickness: number;
  plateCount: number;
  plateFy: number;
  plateFu: number;
  boltClass: string;
  boltDiameter: number;
  holeDiameter: number;
  boltRows: number;
  boltsPerRow: number;
  pitch: number;
  gauge: number;
  endDistance: number;
  edgeDistance: number;
  shearPlanes: number;
  eccentricity: number;
  weldThroat: number;
  weldFu: number;
  weldBetaW: number;
  groupMethod: BoltGroupMethod;
}

export interface FoundationBlock {
  id: string;
  jointId: string;
  label: string;
  blockLength: number;
  blockWidth: number;
  blockDepth: number;
  concreteFck: number;
  groutFck: number;
  groutThickness: number;
  anchorCount: number;
  anchorClass: string;
  anchorDiameter: number;
  anchorStressArea: number;
  anchorEmbedment: number;
  anchorEdgeDistance: number;
}

export interface ForceAction {
  id: string;
  loadCaseId: string;
  force: number;
}

export interface JointForceAction {
  id: string;
  loadCaseId: string;
  shear: number;
  tension: number;
}

export interface FatigueBand {
  id: string;
  deltaSigma: number;
  cycles: number;
}

export type En1993AnnexChoice = "En" | "De";

export type FrameActionKind = "NodalForce" | "NodalMoment" | "BarUniform";

export interface FrameAction {
  id: string;
  loadCaseId: string;
  targetId: string;
  kind: FrameActionKind;
  fx: number;
  fz: number;
  my: number;
  startRatio: number;
  endRatio: number;
}

export type MemberForceBasis = "FrameDerived" | "Explicit";

export interface FrameMemberBasis {
  id: string;
  memberId: string;
  basis: MemberForceBasis;
}

export type HollowFabrication = "Unset" | "HotFinished" | "ColdFormed";

export type BoltGroupMethod = "Elastic" | "InstantaneousCentre";

export type StressRelief = "AsWelded" | "StressRelieved" | "NonWelded";

export interface FatigueStress {
  id: string;
  detailId: string;
  maxCaseId: string;
  minCaseId: string;
  fibreZ: number;
  fibreY: number;
  relief: StressRelief;
  concentration: number;
  thickness: number;
  cycles: number;
}

export type BucklingPlane = "MajorAxis" | "MinorAxis";

export type FrameSway = "NonSway" | "Sway";

export type NodeARestraint = "Framed" | "Fixed" | "Pinned";

export type NodeBRestraint = "Framed" | "Fixed" | "Pinned";

export interface BucklingLength {
  id: string;
  memberId: string;
  plane: BucklingPlane;
  sway: FrameSway;
  restraintA: NodeARestraint;
  columnStiffnessA: number;
  beamStiffnessA: number;
  restraintB: NodeBRestraint;
  columnStiffnessB: number;
  beamStiffnessB: number;
}

export type FormingProcess = "RollForming" | "OtherForming";

export interface FormingGain {
  id: string;
  memberId: string;
  forming: FormingProcess;
  ultimateStrength: number;
  grossArea: number;
  bends: number;
  usedYield: number;
}

export interface MaterialDuctility {
  id: string;
  materialId: string;
  elongation: number;
  ultimateStrain: number;
}

export type FastenerKind = "SelfTappingScrew" | "BlindRivet";

export interface FastenedJoint {
  id: string;
  memberId: string;
  kind: FastenerKind;
  diameter: number;
  washerDiameter: number;
  count: number;
  perRow: number;
  headThickness: number;
  baseThickness: number;
  headStrength: number;
  baseStrength: number;
  endDistance: number;
  edgeDistance: number;
  pitch: number;
  gauge: number;
  sheetWidth: number;
  shearForce: number;
  tensionForce: number;
  shearResistance: number;
}

export type FatigueConsequence = "Low" | "High";

export const parseEn1993Snapshot: NormWireReader<En1993Snapshot> = normWireObject<En1993Snapshot>({ annex: normWireRequired(normWireLiteral("En", "De")), materials: normWireRequired(normWireArray(normWireRef(() => parseSteelMaterial))), sections: normWireRequired(normWireArray(normWireRef(() => parseSteelSection))), members: normWireRequired(normWireArray(normWireRef(() => parseSteelMember))), loadCases: normWireRequired(normWireArray(normWireRef(() => parseLoadCase))), memberActions: normWireRequired(normWireArray(normWireRef(() => parseMemberAction))), joints: normWireRequired(normWireArray(normWireRef(() => parseSteelJoint))), fatigueDetails: normWireRequired(normWireArray(normWireRef(() => parseFatigueDetail))), fireExposures: normWireRequired(normWireArray(normWireRef(() => parseFireExposure))), coldFormedMembers: normWireRequired(normWireArray(normWireRef(() => parseColdFormedMember))), platedPanels: normWireRequired(normWireArray(normWireRef(() => parsePlatedPanel))), siloShells: normWireRequired(normWireArray(normWireRef(() => parseSiloShell))), tensionComponents: normWireRequired(normWireArray(normWireRef(() => parseTensionComponent))), bridgeFatigue: normWireRequired(normWireArray(normWireRef(() => parseBridgeFatigue))), towerLegs: normWireRequired(normWireArray(normWireRef(() => parseTowerLeg))), piles: normWireRequired(normWireArray(normWireRef(() => parseSteelPile))), craneRunways: normWireRequired(normWireArray(normWireRef(() => parseCraneRunway))), storeys: normWireRequired(normWireArray(normWireRef(() => parseStorey))), restraints: normWireRequired(normWireArray(normWireRef(() => parseRestraint))), builtUpMembers: normWireRequired(normWireArray(normWireRef(() => parseBuiltUpMember))), weldGroups: normWireRequired(normWireArray(normWireRef(() => parseWeldGroup))), parametricSections: normWireRequired(normWireArray(normWireRef(() => parseParametricSection))), hollowJoints: normWireRequired(normWireArray(normWireRef(() => parseHollowJoint))), jointRows: normWireRequired(normWireArray(normWireRef(() => parseJointRow))), frameNodes: normWireRequired(normWireArray(normWireRef(() => parseFrameNode))), frameBars: normWireRequired(normWireArray(normWireRef(() => parseFrameBar))), placements: normWireRequired(normWireArray(normWireRef(() => parsePlacement))), jointPlates: normWireRequired(normWireArray(normWireRef(() => parseJointPlate))), foundationBlocks: normWireRequired(normWireArray(normWireRef(() => parseFoundationBlock))), reliabilityClass: normWireRequired(normWireLiteral("RC1", "RC2", "RC3")), frameActions: normWireRequired(normWireArray(normWireRef(() => parseFrameAction))), frameMemberBases: normWireRequired(normWireArray(normWireRef(() => parseFrameMemberBasis))), fatigueStresses: normWireRequired(normWireArray(normWireRef(() => parseFatigueStress))), bucklingLengths: normWireRequired(normWireArray(normWireRef(() => parseBucklingLength))), formingGains: normWireRequired(normWireArray(normWireRef(() => parseFormingGain))), materialDuctility: normWireRequired(normWireArray(normWireRef(() => parseMaterialDuctility))), fastenedJoints: normWireRequired(normWireArray(normWireRef(() => parseFastenedJoint))), cases: normWireRequired(normWireArray(normWireRef(() => parseCaseRow))) });
export const parseCaseNumber: NormWireReader<CaseNumber> = normWireObject<CaseNumber>({ id: normWireRequired(normWireString), value: normWireRequired(normWireNumber) });
export const parseCaseText: NormWireReader<CaseText> = normWireObject<CaseText>({ id: normWireRequired(normWireString), value: normWireRequired(normWireString) });
export const parseCaseRow: NormWireReader<CaseRow> = normWireObject<CaseRow>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), entryId: normWireRequired(normWireString), numbers: normWireRequired(normWireArray(normWireRef(() => parseCaseNumber))), texts: normWireRequired(normWireArray(normWireRef(() => parseCaseText))) });
export const parseMaterialKind: NormWireReader<MaterialKind> = normWireLiteral("Carbon", "Stainless");
export const parseSteelMaterial: NormWireReader<SteelMaterial> = normWireObject<SteelMaterial>({ id: normWireRequired(normWireString), grade: normWireRequired(normWireString), fy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), fu: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), eModulus: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), gModulus: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), subgrade: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseMaterialKind)), rambergOsgoodN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseSectionKind: NormWireReader<SectionKind> = normWireLiteral("RolledI", "WeldedI", "Hss", "Chs", "Angle");
export const parseSteelSection: NormWireReader<SteelSection> = normWireObject<SteelSection>({ id: normWireRequired(normWireString), designation: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseSectionKind)), h: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), b: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), tw: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), tf: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), r: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), area: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), shearAreaY: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearAreaZ: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), iy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), iz: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), it: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), iw: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wElY: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), wElZ: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), wPlY: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), wPlZ: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), areaNet: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fabrication: normWireRequired(normWireRef(() => parseHollowFabrication)) });
export const parseWarpingSupport: NormWireReader<WarpingSupport> = normWireLiteral("Fork", "Fixed", "FixedFork", "Cantilever");
export const parseSteelMemberType: NormWireReader<SteelMemberType> = normWireLiteral("Beam", "Column", "BeamColumn", "Brace", "Tie");
export const parseLoadApplication: NormWireReader<LoadApplication> = normWireLiteral("ShearCenter", "TopFlange", "BottomFlange");
export const parseMomentDiagram: NormWireReader<MomentDiagram> = normWireLiteral("Linear", "Uniform", "Parabolic");
export const parseAnalysisKind: NormWireReader<AnalysisKind> = normWireLiteral("Elastic", "Plastic");
export const parseStainlessForming: NormWireReader<StainlessForming> = normWireLiteral("Unset", "ColdFormedOpen", "WeldedOpen", "Hollow");
export const parseTorsionLoad: NormWireReader<TorsionLoad> = normWireLiteral("Point", "Udl");
export const parseSteelMember: NormWireReader<SteelMember> = normWireObject<SteelMember>({ id: normWireRequired(normWireString), label: normWireRequired(normWireString), memberType: normWireRequired(normWireRef(() => parseSteelMemberType)), sectionId: normWireRequired(normWireString), materialId: normWireRequired(normWireString), length: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), bucklingLengthY: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), bucklingLengthZ: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), ltbLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), ltbRestraintSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), loadApplication: normWireRequired(normWireRef(() => parseLoadApplication)), endMomentRatioPsi: normWireRequired(normWireNumber), momentDiagram: normWireRequired(normWireRef(() => parseMomentDiagram)), deflectionLimitRatio: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), analysis: normWireRequired(normWireRef(() => parseAnalysisKind)), stainlessForming: normWireRequired(normWireRef(() => parseStainlessForming)), designTemperature: normWireRequired(normWireNumber), toughnessStressRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), radiationShift: normWireRequired(normWireNumber), stressShift: normWireRequired(normWireNumber), marginShift: normWireRequired(normWireNumber), strainRateShift: normWireRequired(normWireNumber), coldFormingRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webMaterialId: normWireRequired(normWireString), torsionLoad: normWireRequired(normWireRef(() => parseTorsionLoad)), torquePosition: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), warpingSupport: normWireRequired(normWireRef(() => parseWarpingSupport)) });
export const parseActionKind: NormWireReader<ActionKind> = normWireLiteral("Permanent", "Imposed", "Wind", "Snow", "Accidental");
export const parseLoadCase: NormWireReader<LoadCase> = normWireObject<LoadCase>({ id: normWireRequired(normWireString), name: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseActionKind)), category: normWireRequired(normWireString) });
export const parseDesignAction: NormWireReader<DesignAction> = normWireObject<DesignAction>({ n: normWireRequired(normWireNumber), vy: normWireRequired(normWireNumber), vz: normWireRequired(normWireNumber), my: normWireRequired(normWireNumber), mz: normWireRequired(normWireNumber), t: normWireRequired(normWireNumber) });
export const parseMemberAction: NormWireReader<MemberAction> = normWireObject<MemberAction>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), action: normWireRequired(normWireRef(() => parseDesignAction)) });
export const parseStiffnessClass: NormWireReader<StiffnessClass> = normWireLiteral("Unset", "Rigid", "SemiRigid", "Pinned");
export const parseJointKind: NormWireReader<JointKind> = normWireLiteral("Bolted", "Welded", "EndPlate", "BasePlate");
export const parseJointCategory: NormWireReader<JointCategory> = normWireLiteral("A", "B", "C");
export const parseSteelJoint: NormWireReader<SteelJoint> = normWireObject<SteelJoint>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseJointKind)), memberId: normWireRequired(normWireString), boltClass: normWireRequired(normWireString), boltDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltRows: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), boltsPerRow: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), pitch: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), gauge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), endDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearPlanes: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), plateThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldThroat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldGrade: normWireRequired(normWireString), actions: normWireRequired(normWireArray(normWireRef(() => parseJointForceAction))), category: normWireRequired(normWireRef(() => parseJointCategory)), frictionMu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), preloadForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), slipFactorKs: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), frictionSurfaces: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), plateFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltToWeb: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), extensionToFlange: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), extensionEdge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), alphaFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltStressArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltGripLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnFlangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnWebThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnWebDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnWebShearArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnRootRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnWebStress: normWireRequired(normWireNumber), beamFlangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionLever: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), momentDemand: normWireRequired(normWireNumber), beamMomentResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), columnMomentResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamSpan: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bracedFrame: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), stiffnessRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), transformationParameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), assumedClass: normWireRequired(normWireRef(() => parseStiffnessClass)), basePlateLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteFcd: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteAreaA0: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteAreaA1: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), jointCoefficient: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseNormalForce: normWireRequired(normWireNumber), baseMoment: normWireRequired(normWireNumber), baseLeverLeft: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), baseLeverRight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamWebThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamWebFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldForceLongitudinal: normWireRequired(normWireNumber), weldForceTransverse: normWireRequired(normWireNumber) });
export const parseFatigueMethod: NormWireReader<FatigueMethod> = normWireLiteral("DamageTolerant", "SafeLife");
export const parseFatigueDetail: NormWireReader<FatigueDetail> = normWireObject<FatigueDetail>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), category: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), method: normWireRequired(normWireRef(() => parseFatigueMethod)), spectrum: normWireRequired(normWireArray(normWireRef(() => parseFatigueBand))), stressHistory: normWireRequired(normWireString), consequence: normWireRequired(normWireRef(() => parseFatigueConsequence)) });
export const parseFireRating: NormWireReader<FireRating> = normWireLiteral("R30", "R60", "R90", "R120");
export const parseFireExposure: NormWireReader<FireExposure> = normWireObject<FireExposure>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), rating: normWireRequired(normWireRef(() => parseFireRating)), protectionThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sectionFactor: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), mu0: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), designTemperature: normWireRequired(normWireNumber), protectionConductivity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), protectionDensity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), protectionSpecificHeat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseColdFormedMember: NormWireReader<ColdFormedMember> = normWireObject<ColdFormedMember>({ id: normWireRequired(normWireString), bBar: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), kSigma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), psi: normWireRequired(normWireNumber), fy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), grossResistance: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), flangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lipLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webSlope: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), oppositeFlangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), springFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cornerRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), supportReaction: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), supportLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cripplingCategory: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), stiffenedSupport: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), bendingMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), momentResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sheetingStiffness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), requiredRestraintStiffness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), purlinSpan: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), purlinLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), purlinLateralRatio: normWireRequired(normWireNumber) });
export const parseStiffenerShape: NormWireReader<StiffenerShape> = normWireLiteral("None", "Flat", "Tee", "Angle");
export const parsePatchLoadType: NormWireReader<PatchLoadType> = normWireLiteral("Unset", "Through", "OneFlangeNearEnd", "EndFlange");
export const parsePlatedPanel: NormWireReader<PlatedPanel> = normWireObject<PlatedPanel>({ id: normWireRequired(normWireString), a: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), b: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), fy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), kSigma: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), stiffenerInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerEccentricity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerAlpha: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionStress: normWireRequired(normWireNumber), halfWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), equivalentSpan: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), hogging: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), patchType: normWireRequired(normWireRef(() => parsePatchLoadType)), patchForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), patchLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), patchOffset: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), longitudinalOffset: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), longitudinalInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), patchMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), patchMomentResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bendingMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plasticMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), transverseStiffenerInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeInducedK: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stressX: normWireRequired(normWireNumber), stressZ: normWireRequired(normWireNumber), shearStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), alphaCr: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), corrugationFlat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), corrugationProjection: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), corrugationDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerShape: normWireRequired(normWireRef(() => parseStiffenerShape)), stiffenerDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerFlangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffenerFlangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralPressure: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralPressureCoefficient: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), steelGrade: normWireRequired(normWireString), steelSubgrade: normWireRequired(normWireString), designTemperature: normWireRequired(normWireNumber) });
export const parseFabricationToleranceClass: NormWireReader<FabricationToleranceClass> = normWireLiteral("Unset", "A", "B", "C");
export const parseSiloShell: NormWireReader<SiloShell> = normWireObject<SiloShell>({ id: normWireRequired(normWireString), thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), radius: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), k: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), gamma: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), length: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fabricationClass: normWireRequired(normWireRef(() => parseFabricationToleranceClass)), meridionalStress: normWireRequired(normWireNumber), hoopStress: normWireRequired(normWireNumber), shellShearStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boundaryFactorAxial: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boundaryFactorHoop: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boundaryFactorShear: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wallFriction: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), planArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), planPerimeter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), liquidDensity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), liquidHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), courseElevation: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), internalPressure: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), externalPressure: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), temperatureChange: normWireRequired(normWireNumber), ringSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), ringArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), ringInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), ringOffset: normWireRequired(normWireNumber) });
export const parseTensionComponent: NormWireReader<TensionComponent> = normWireObject<TensionComponent>({ id: normWireRequired(normWireString), fUk: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fK: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), partialFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableHorizontalForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cableUnitWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), threadFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), rodStressArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), rodFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinPlateThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinGap: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinOuterThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinInnerThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinFup: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinFyp: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pinPlateFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseBridgeFatigue: NormWireReader<BridgeFatigue> = normWireObject<BridgeFatigue>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), lambda: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), phi2: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), deltaSigmaP: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), category: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), method: normWireRequired(normWireRef(() => parseFatigueMethod)), heavyVehicleWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), referenceWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), observedTraffic: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), secondLaneTraffic: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), secondLaneWeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lambda1: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lambdaMax: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), detailId: normWireRequired(normWireString), plateThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), deckThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), troughSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), troughWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), troughThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), crossbeamSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), surfacingThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wheelLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wheelPatch: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), consequence: normWireRequired(normWireRef(() => parseFatigueConsequence)) });
export const parseLatticeKind: NormWireReader<LatticeKind> = normWireLiteral("Unset", "Leg", "Diagonal", "Redundant");
export const parseTowerLeg: NormWireReader<TowerLeg> = normWireObject<TowerLeg>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), forceCoefficient: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dynamicFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), latticeKind: normWireRequired(normWireRef(() => parseLatticeKind)), slenderness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), diameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), height: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bendingStiffness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), massPerLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), strouhal: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), logDecrement: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), airDensity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), meanWindSpeed: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), crossingRate: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), kFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), kwFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralForceCoefficient: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), permittedAmplitudeRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), ringMode: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shellThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), guyArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), guyAngle: normWireRequired(normWireNumber), guyLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseSheetPileEnvironment: NormWireReader<SheetPileEnvironment> = normWireLiteral("Unset", "UndisturbedSoil", "PollutedSoil", "CompactedFill", "NonCompactedFill");
export const parseSteelPile: NormWireReader<SteelPile> = normWireObject<SteelPile>({ id: normWireRequired(normWireString), sectionId: normWireRequired(normWireString), materialId: normWireRequired(normWireString), drivingStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), embeddedLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shaftPerimeter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), environment: normWireRequired(normWireRef(() => parseSheetPileEnvironment)), designLife: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wallThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), interlockBendingFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), interlockStiffnessFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sectionModulus: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designShear: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), interlockShear: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseCraneRunway: NormWireReader<CraneRunway> = normWireObject<CraneRunway>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), wheelContactLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dispersion: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), fy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), phi: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseForceAction))), maxWheelLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), loadFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), railInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), railFixed: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), flangeEffectiveWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), flangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wheelEccentricity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), torsionConstant: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), longitudinalStress: normWireRequired(normWireNumber), railRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), railContactWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), craneNu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), craneKq: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), damageExponent: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stressRange: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), detailCategoryStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fatiguePhi: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseStorey: NormWireReader<Storey> = normWireObject<Storey>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), verticalLoad: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), horizontalLoad: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), drift: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), columns: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), plasticAnalysis: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), buildingHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), bracingLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bracingLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bracingDeflection: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseRestraintSupport: NormWireReader<RestraintSupport> = normWireLiteral("Fork", "Fixed");
export const parseRestraintDistribution: NormWireReader<RestraintDistribution> = normWireLiteral("Uniform", "Udl", "Linear");
export const parseRestraint: NormWireReader<Restraint> = normWireObject<Restraint>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), startSupport: normWireRequired(normWireRef(() => parseRestraintSupport)), endSupport: normWireRequired(normWireRef(() => parseRestraintSupport)), intermediatePosition: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), torsionalSpring: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralSpringPosition: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralSpringStiffness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), loadHeight: normWireRequired(normWireNumber), loadDistribution: normWireRequired(normWireRef(() => parseRestraintDistribution)), designMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designAxial: normWireRequired(normWireNumber), generalMethod: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), hingeToRestraint: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseChordShape: NormWireReader<ChordShape> = normWireLiteral("Unset", "Channel", "I", "Rhs", "Chs");
export const parseBuiltUpKind: NormWireReader<BuiltUpKind> = normWireLiteral("Laced", "Battened", "Closely");
export const parseBuiltUpMember: NormWireReader<BuiltUpMember> = normWireObject<BuiltUpMember>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseBuiltUpKind)), chordArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), panelSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), planes: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), battenInertia: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), diagonalArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), diagonalLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designAxial: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), designMoment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), backToBack: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), minRadius: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chainSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordShape: normWireRequired(normWireRef(() => parseChordShape)), chordDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordFlangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordWebThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseWeldPattern: NormWireReader<WeldPattern> = normWireLiteral("Line", "TwoLines", "Box");
export const parseWeldGroup: NormWireReader<WeldGroup> = normWireObject<WeldGroup>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), pattern: normWireRequired(normWireRef(() => parseWeldPattern)), throat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), width: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), depth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearForce: normWireRequired(normWireNumber), eccentricity: normWireRequired(normWireNumber), steelFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), betaW: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseParametricShape: NormWireReader<ParametricShape> = normWireLiteral("WeldedI", "Rhs", "Chs", "Angle");
export const parseParametricSection: NormWireReader<ParametricSection> = normWireObject<ParametricSection>({ id: normWireRequired(normWireString), sectionId: normWireRequired(normWireString), label: normWireRequired(normWireString), shape: normWireRequired(normWireRef(() => parseParametricShape)), height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), width: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), flangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tolerance: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
export const parseHollowJoint: NormWireReader<HollowJoint> = normWireObject<HollowJoint>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), chordWidth: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), chordHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), chordThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), chordFy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), chordStress: normWireRequired(normWireNumber), brace1Width: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace1Height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace1Thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace1Angle: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace1Force: normWireRequired(normWireNumber), brace2Width: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace2Height: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace2Thickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace2Angle: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), brace2Force: normWireRequired(normWireNumber), gap: normWireRequired(normWireNumber), braceFy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
export const parseJointRowType: NormWireReader<JointRowType> = normWireLiteral("Extended", "FirstBelow", "Inner");
export const parseJointRow: NormWireReader<JointRow> = normWireObject<JointRow>({ id: normWireRequired(normWireString), jointId: normWireRequired(normWireString), label: normWireRequired(normWireString), rowType: normWireRequired(normWireRef(() => parseJointRowType)), lever: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltToWeb: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), extensionToFlange: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), extensionEdge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), alphaFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pitchToPrevious: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bolts: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), boltDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltStressArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), gripLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltClass: normWireRequired(normWireString), groupWithPrevious: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})) });
export const parseFrameNodeSupport: NormWireReader<FrameNodeSupport> = normWireLiteral("Free", "Pinned", "Fixed", "Roller");
export const parseFrameNode: NormWireReader<FrameNode> = normWireObject<FrameNode>({ id: normWireRequired(normWireString), label: normWireRequired(normWireString), x: normWireRequired(normWireNumber), z: normWireRequired(normWireNumber), support: normWireRequired(normWireRef(() => parseFrameNodeSupport)), loadX: normWireRequired(normWireNumber), loadZ: normWireRequired(normWireNumber) });
export const parseFrameBarRelease: NormWireReader<FrameBarRelease> = normWireLiteral("Rigid", "Pinned", "SemiRigid");
export const parseFrameBar: NormWireReader<FrameBar> = normWireObject<FrameBar>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), label: normWireRequired(normWireString), startNodeId: normWireRequired(normWireString), endNodeId: normWireRequired(normWireString), releaseStart: normWireRequired(normWireRef(() => parseFrameBarRelease)), releaseEnd: normWireRequired(normWireRef(() => parseFrameBarRelease)) });
export const parsePlacement: NormWireReader<Placement> = normWireObject<Placement>({ id: normWireRequired(normWireString), x: normWireRequired(normWireNumber), y: normWireRequired(normWireNumber), z: normWireRequired(normWireNumber), yaw: normWireRequired(normWireNumber) });
export const parseJointPlate: NormWireReader<JointPlate> = normWireObject<JointPlate>({ id: normWireRequired(normWireString), jointId: normWireRequired(normWireString), label: normWireRequired(normWireString), role: normWireRequired(normWireString), plateHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), plateFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltClass: normWireRequired(normWireString), boltDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), holeDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), boltRows: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), boltsPerRow: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), pitch: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), gauge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), endDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearPlanes: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), eccentricity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldThroat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), weldBetaW: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), groupMethod: normWireRequired(normWireRef(() => parseBoltGroupMethod)) });
export const parseFoundationBlock: NormWireReader<FoundationBlock> = normWireObject<FoundationBlock>({ id: normWireRequired(normWireString), jointId: normWireRequired(normWireString), label: normWireRequired(normWireString), blockLength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), blockWidth: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), blockDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), concreteFck: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), groutFck: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), groutThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), anchorClass: normWireRequired(normWireString), anchorDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorStressArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorEmbedment: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), anchorEdgeDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseForceAction: NormWireReader<ForceAction> = normWireObject<ForceAction>({ id: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), force: normWireRequired(normWireNumber) });
export const parseJointForceAction: NormWireReader<JointForceAction> = normWireObject<JointForceAction>({ id: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), shear: normWireRequired(normWireNumber), tension: normWireRequired(normWireNumber) });
export const parseFatigueBand: NormWireReader<FatigueBand> = normWireObject<FatigueBand>({ id: normWireRequired(normWireString), deltaSigma: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cycles: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseEn1993AnnexChoice: NormWireReader<En1993AnnexChoice> = normWireLiteral("En", "De");
export const parseFrameActionKind: NormWireReader<FrameActionKind> = normWireLiteral("NodalForce", "NodalMoment", "BarUniform");
export const parseFrameAction: NormWireReader<FrameAction> = normWireObject<FrameAction>({ id: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), targetId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseFrameActionKind)), fx: normWireRequired(normWireNumber), fz: normWireRequired(normWireNumber), my: normWireRequired(normWireNumber), startRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), endRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})) });
export const parseMemberForceBasis: NormWireReader<MemberForceBasis> = normWireLiteral("FrameDerived", "Explicit");
export const parseFrameMemberBasis: NormWireReader<FrameMemberBasis> = normWireObject<FrameMemberBasis>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), basis: normWireRequired(normWireRef(() => parseMemberForceBasis)) });
export const parseHollowFabrication: NormWireReader<HollowFabrication> = normWireLiteral("Unset", "HotFinished", "ColdFormed");
export const parseBoltGroupMethod: NormWireReader<BoltGroupMethod> = normWireLiteral("Elastic", "InstantaneousCentre");
export const parseStressRelief: NormWireReader<StressRelief> = normWireLiteral("AsWelded", "StressRelieved", "NonWelded");
export const parseFatigueStress: NormWireReader<FatigueStress> = normWireObject<FatigueStress>({ id: normWireRequired(normWireString), detailId: normWireRequired(normWireString), maxCaseId: normWireRequired(normWireString), minCaseId: normWireRequired(normWireString), fibreZ: normWireRequired(normWireNumber), fibreY: normWireRequired(normWireNumber), relief: normWireRequired(normWireRef(() => parseStressRelief)), concentration: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), thickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), cycles: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
export const parseBucklingPlane: NormWireReader<BucklingPlane> = normWireLiteral("MajorAxis", "MinorAxis");
export const parseFrameSway: NormWireReader<FrameSway> = normWireLiteral("NonSway", "Sway");
export const parseNodeARestraint: NormWireReader<NodeARestraint> = normWireLiteral("Framed", "Fixed", "Pinned");
export const parseNodeBRestraint: NormWireReader<NodeBRestraint> = normWireLiteral("Framed", "Fixed", "Pinned");
export const parseBucklingLength: NormWireReader<BucklingLength> = normWireObject<BucklingLength>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), plane: normWireRequired(normWireRef(() => parseBucklingPlane)), sway: normWireRequired(normWireRef(() => parseFrameSway)), restraintA: normWireRequired(normWireRef(() => parseNodeARestraint)), columnStiffnessA: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamStiffnessA: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), restraintB: normWireRequired(normWireRef(() => parseNodeBRestraint)), columnStiffnessB: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), beamStiffnessB: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseFormingProcess: NormWireReader<FormingProcess> = normWireLiteral("RollForming", "OtherForming");
export const parseFormingGain: NormWireReader<FormingGain> = normWireObject<FormingGain>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), forming: normWireRequired(normWireRef(() => parseFormingProcess)), ultimateStrength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), grossArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bends: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), usedYield: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseMaterialDuctility: NormWireReader<MaterialDuctility> = normWireObject<MaterialDuctility>({ id: normWireRequired(normWireString), materialId: normWireRequired(normWireString), elongation: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), ultimateStrain: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
export const parseFastenerKind: NormWireReader<FastenerKind> = normWireLiteral("SelfTappingScrew", "BlindRivet");
export const parseFastenedJoint: NormWireReader<FastenedJoint> = normWireObject<FastenedJoint>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseFastenerKind)), diameter: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), washerDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), count: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), perRow: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), headThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), baseThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), headStrength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), baseStrength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), endDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), pitch: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), gauge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), sheetWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearForce: normWireRequired(normWireNumber), tensionForce: normWireRequired(normWireNumber), shearResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseFatigueConsequence: NormWireReader<FatigueConsequence> = normWireLiteral("Low", "High");
