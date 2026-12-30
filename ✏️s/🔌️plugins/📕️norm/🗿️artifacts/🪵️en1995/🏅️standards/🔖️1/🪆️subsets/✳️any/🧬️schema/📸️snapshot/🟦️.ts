/** 📸️ `En1995Snapshot` wire twin: the persisted snapshot and every record it holds, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireBoolean, normWireInteger, normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRef, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface En1995Snapshot {
  /** @state artifact */
  annex: "En" | "De";
  /** @state artifact */
  members: TimberMember[];
  /** @state artifact */
  connections: TimberConnection[];
  /** @state artifact */
  ulsEquation: UlsEquation;
  /** @state artifact */
  cases: CaseRow[];
  /** @state artifact */
  placements: Placement[];
  /** @state artifact */
  tapers: Taper[];
  /** @state artifact */
  cutouts: Cutout[];
  /** @state artifact */
  fasteners: Fastener[];
  /** @state artifact */
  panels: Panel[];
  /** @state artifact */
  floors: Floor[];
  /** @state artifact */
  diaphragms: Diaphragm[];
  /** @state artifact */
  trusses: Truss[];
  /** @state artifact */
  bracings: Bracing[];
  /** @state artifact */
  decks: Deck[];
  /** @state artifact */
  reliabilityClass: "RC1" | "RC2" | "RC3";
}

export type UlsEquation = "eq610" | "eq610ab";

export type FastenerType = "nail" | "screw" | "bolt" | "dowel";

export type LoadDirection = "notEntered" | "alongGrain" | "atAngle";

export interface TimberConnection {
  id: string;
  labelEn: string;
  labelDe: string;
  fastenerType: FastenerType;
  strengthClass: StrengthClass;
  serviceClass: number;
  diameterM: number;
  number: number;
  rows: number;
  spacingM: number;
  edgeDistanceM: number;
  endDistanceM: number;
  t1M: number;
  t2M: number;
  steelPlate: boolean;
  steelPlateThicknessM: number;
  shearPlanes: number;
  fUK: number;
  loadDirection: LoadDirection;
  loadAngleRad: number;
  actions: ConnectionAction[];
}

export interface Placement {
  id: string;
  x: number;
  y: number;
  z: number;
  yaw: number;
}

export interface Taper {
  id: string;
  memberId: string;
  kind: TaperKind;
  taperAngleRad: number;
  apexDepthM: number;
  innerRadiusM: number;
  lamellaThicknessM: number;
  apexAngleRad: number;
  tensionSide: TensionSide;
  rods: number;
  rodResistanceN: number;
}

export interface Cutout {
  id: string;
  memberId: string;
  kind: CutoutKind;
  face: CutoutFace;
  distanceM: number;
  lengthM: number;
  depthM: number;
  centreHeightM: number;
  slope: number;
  rods: number;
  rodResistanceN: number;
}

export interface FastenerPosition {
  id: string;
  xM: number;
  yM: number;
}

export interface Fastener {
  id: string;
  connectionId: string;
  memberId: string;
  columns: number;
  lines: number;
  spacingParallelM: number;
  spacingPerpendicularM: number;
  endDistanceM: number;
  edgeDistanceM: number;
  offsetXM: number;
  offsetYM: number;
  loadAngleRad: number;
  positions: FastenerPosition[];
}

export interface PanelLayer {
  id: string;
  thicknessM: number;
  orientation: LayerOrientation;
  grade: string;
}

export interface Panel {
  id: string;
  strengthClass: StrengthClass;
  serviceClass: number;
  loadDuration: LoadDurationClass;
  layers: PanelLayer[];
  spanM: number;
  widthM: number;
  loadPa: number;
  fireDurationS: number;
}

export interface Floor {
  id: string;
  memberId: string;
  spanM: number;
  widthM: number;
  joistSpacingM: number;
  eiLNM2PerM: number;
  eiBNM2PerM: number;
  massKgPerM2: number;
  dampingRatio: number;
  permanentLoadPa: number;
  imposedLoadPa: number;
  psi2: number;
}

export interface Diaphragm {
  id: string;
  kind: DiaphragmKind;
  method: DiaphragmMethod;
  panelWidthM: number;
  wallHeightM: number;
  fastenerSpacingM: number;
  panels: number;
  fastenerCapacityN: number;
  shearEdN: number;
  holdDownN: number;
  diaphragmForceN: number;
  diaphragmLengthM: number;
  shearResistanceNPerM: number;
}

export interface Truss {
  id: string;
  kind: TrussKind;
  product: BracingProduct;
  spanM: number;
  heightM: number;
  bays: number;
  chordWidthM: number;
  chordDepthM: number;
  webWidthM: number;
  webDepthM: number;
  chordForceN: number;
  restraintLengthM: number;
  bracingCapacityNPerM: number;
}

export interface Bracing {
  id: string;
  kind: BracingKind;
  memberId: string;
  stabilisedCount: number;
  spacingM: number;
  lengthM: number;
  braceWidthM: number;
  braceDepthM: number;
  compressionForceN: number;
  resistanceN: number;
  stiffnessNPerM: number;
}

export interface Deck {
  id: string;
  laminationProduct: LaminationProduct;
  barProduct: PrestressBarProduct;
  spanM: number;
  deckWidthM: number;
  deckDepthM: number;
  laminationWidthM: number;
  barSpacingM: number;
  barDiameterM: number;
  plateSideM: number;
  initialPrestressPa: number;
  lossRelaxation: number;
  lossCreep: number;
  lossMoisture: number;
  barResistancePa: number;
  shearStressPa: number;
  compressionPerpendicularPa: number;
  wheelLoadN: number;
  wheelContactM: number;
}

export interface ConnectionAction {
  id: string;
  kind: ActionKind;
  category: ImposedCategory;
  loadDuration: LoadDurationClass;
  fKN: number;
}

export type StrengthClass = "c14" | "c16" | "c18" | "c20" | "c22" | "c24" | "c27" | "c30" | "c35" | "c40" | "c45" | "c50" | "d18" | "d24" | "d30" | "d35" | "d40" | "d50" | "d60" | "d70" | "gl20h" | "gl22h" | "gl24h" | "gl26h" | "gl28h" | "gl30h" | "gl32h" | "gl20c" | "gl22c" | "gl24c" | "gl26c" | "gl28c" | "gl30c" | "gl32c" | "lvl32" | "clt100" | "t14" | "t22" | "t30";

export interface TimberMember {
  id: string;
  labelEn: string;
  labelDe: string;
  role: MemberRole;
  strengthClass: StrengthClass;
  serviceClass: number;
  support: SupportType;
  bM: number;
  hM: number;
  spanM: number;
  supportLengthM: number;
  bearingLengthM: number;
  bucklingLengthYM: number;
  bucklingLengthZM: number;
  lateralRestraintSpacingM: number;
  notchDepthM: number;
  notchDistanceM: number;
  massKgPerM: number;
  massKgPerM2: number;
  dampingXi: number;
  fireDurationS: number;
  bridgeNObs: number;
  bridgeTLYears: number;
  bridgeBeta: number;
  bridgeA: number;
  bridgeB: number;
  bridgeCrowdPerM2: number;
  bridgeDeckWidthM: number;
  actions: CharacteristicAction[];
}

export type ActionKind = "permanent" | "imposed" | "snow" | "wind" | "accidental";

export type ImposedCategory = "notImposed" | "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "snowLow" | "snowHigh";

export type LoadDurationClass = "permanent" | "long" | "medium" | "short" | "instantaneous";

export interface CharacteristicAction {
  id: string;
  kind: ActionKind;
  category: ImposedCategory;
  loadDuration: LoadDurationClass;
  qLineNPerM: number;
  fPointN: number;
  mKNm: number;
  vKN: number;
  nKN: number;
  nTKN: number;
  fC90KN: number;
}

export type AnnexChoice = "En" | "De";

export type MemberRole = "beam" | "column" | "floor" | "bridge";

export type SupportType = "simplySupported" | "cantilever" | "continuousTwoSpan";

export type LaminationProduct = "solid" | "glulam";

export type PrestressBarProduct = "threaded-bar" | "smooth-bar";

export type TaperKind = "single-tapered" | "double-tapered" | "curved" | "pitched-cambered";

export type TensionSide = "tension" | "compression";

export type CutoutKind = "notch" | "hole";

export type CutoutFace = "bottom" | "top";

export type DiaphragmKind = "wall" | "floor" | "roof";

export type DiaphragmMethod = "method-a" | "method-b";

export type TrussKind = "warren" | "pratt" | "howe" | "king-post";

export type BracingProduct = "solid" | "engineered";

export type BracingKind = "plan-bracing" | "bridging" | "elastic-restraint";

export type LayerOrientation = "longitudinal" | "transverse";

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

export const parseEn1995Snapshot: NormWireReader<En1995Snapshot> = normWireObject<En1995Snapshot>({ annex: normWireRequired(normWireLiteral("En", "De")), members: normWireRequired(normWireArray(normWireRef(() => parseTimberMember))), connections: normWireRequired(normWireArray(normWireRef(() => parseTimberConnection))), ulsEquation: normWireRequired(normWireRef(() => parseUlsEquation)), cases: normWireRequired(normWireArray(normWireRef(() => parseCaseRow))), placements: normWireRequired(normWireArray(normWireRef(() => parsePlacement))), tapers: normWireRequired(normWireArray(normWireRef(() => parseTaper))), cutouts: normWireRequired(normWireArray(normWireRef(() => parseCutout))), fasteners: normWireRequired(normWireArray(normWireRef(() => parseFastener))), panels: normWireRequired(normWireArray(normWireRef(() => parsePanel))), floors: normWireRequired(normWireArray(normWireRef(() => parseFloor))), diaphragms: normWireRequired(normWireArray(normWireRef(() => parseDiaphragm))), trusses: normWireRequired(normWireArray(normWireRef(() => parseTruss))), bracings: normWireRequired(normWireArray(normWireRef(() => parseBracing))), decks: normWireRequired(normWireArray(normWireRef(() => parseDeck))), reliabilityClass: normWireRequired(normWireLiteral("RC1", "RC2", "RC3")) });
export const parseUlsEquation: NormWireReader<UlsEquation> = normWireLiteral("eq610", "eq610ab");
export const parseFastenerType: NormWireReader<FastenerType> = normWireLiteral("nail", "screw", "bolt", "dowel");
export const parseLoadDirection: NormWireReader<LoadDirection> = normWireLiteral("notEntered", "alongGrain", "atAngle");
export const parseTimberConnection: NormWireReader<TimberConnection> = normWireObject<TimberConnection>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), fastenerType: normWireRequired(normWireRef(() => parseFastenerType)), strengthClass: normWireRequired(normWireRef(() => parseStrengthClass)), serviceClass: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), diameterM: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), number: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), rows: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), spacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), endDistanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), t1M: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), t2M: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), steelPlate: normWireRequired(normWireBoolean), steelPlateThicknessM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearPlanes: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), fUK: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), loadDirection: normWireRequired(normWireRef(() => parseLoadDirection)), loadAngleRad: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1.5707963267948966})), actions: normWireRequired(normWireArray(normWireRef(() => parseConnectionAction))) });
export const parsePlacement: NormWireReader<Placement> = normWireObject<Placement>({ id: normWireRequired(normWireString), x: normWireRequired(normWireNumber), y: normWireRequired(normWireNumber), z: normWireRequired(normWireNumber), yaw: normWireRequired(normWireNumber) });
export const parseTaper: NormWireReader<Taper> = normWireObject<Taper>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseTaperKind)), taperAngleRad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), apexDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), innerRadiusM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lamellaThicknessM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), apexAngleRad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), tensionSide: normWireRequired(normWireRef(() => parseTensionSide)), rods: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), rodResistanceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseCutout: NormWireReader<Cutout> = normWireObject<Cutout>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseCutoutKind)), face: normWireRequired(normWireRef(() => parseCutoutFace)), distanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), depthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), centreHeightM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), slope: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), rods: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), rodResistanceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseFastenerPosition: NormWireReader<FastenerPosition> = normWireObject<FastenerPosition>({ id: normWireRequired(normWireString), xM: normWireRequired(normWireNumber), yM: normWireRequired(normWireNumber) });
export const parseFastener: NormWireReader<Fastener> = normWireObject<Fastener>({ id: normWireRequired(normWireString), connectionId: normWireRequired(normWireString), memberId: normWireRequired(normWireString), columns: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), lines: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), spacingParallelM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), spacingPerpendicularM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), endDistanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), edgeDistanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), offsetXM: normWireRequired(normWireNumber), offsetYM: normWireRequired(normWireNumber), loadAngleRad: normWireRequired(normWireNumber), positions: normWireRequired(normWireArray(normWireRef(() => parseFastenerPosition))) });
export const parsePanelLayer: NormWireReader<PanelLayer> = normWireObject<PanelLayer>({ id: normWireRequired(normWireString), thicknessM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), orientation: normWireRequired(normWireRef(() => parseLayerOrientation)), grade: normWireRequired(normWireString) });
export const parsePanel: NormWireReader<Panel> = normWireObject<Panel>({ id: normWireRequired(normWireString), strengthClass: normWireRequired(normWireRef(() => parseStrengthClass)), serviceClass: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), loadDuration: normWireRequired(normWireRef(() => parseLoadDurationClass)), layers: normWireRequired(normWireArray(normWireRef(() => parsePanelLayer))), spanM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), widthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), loadPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fireDurationS: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseFloor: NormWireReader<Floor> = normWireObject<Floor>({ id: normWireRequired(normWireString), memberId: normWireRequired(normWireString), spanM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), widthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), joistSpacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), eiLNM2PerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), eiBNM2PerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), massKgPerM2: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dampingRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), permanentLoadPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), imposedLoadPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), psi2: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})) });
export const parseDiaphragm: NormWireReader<Diaphragm> = normWireObject<Diaphragm>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseDiaphragmKind)), method: normWireRequired(normWireRef(() => parseDiaphragmMethod)), panelWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wallHeightM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), fastenerSpacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), panels: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), fastenerCapacityN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearEdN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), holdDownN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), diaphragmForceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), diaphragmLengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearResistanceNPerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseTruss: NormWireReader<Truss> = normWireObject<Truss>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseTrussKind)), product: normWireRequired(normWireRef(() => parseBracingProduct)), spanM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), heightM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bays: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), chordWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), webDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), chordForceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), restraintLengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bracingCapacityNPerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseBracing: NormWireReader<Bracing> = normWireObject<Bracing>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseBracingKind)), memberId: normWireRequired(normWireString), stabilisedCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), spacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), braceWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), braceDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionForceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), resistanceN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), stiffnessNPerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseDeck: NormWireReader<Deck> = normWireObject<Deck>({ id: normWireRequired(normWireString), laminationProduct: normWireRequired(normWireRef(() => parseLaminationProduct)), barProduct: normWireRequired(normWireRef(() => parsePrestressBarProduct)), spanM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), deckWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), deckDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), laminationWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), barSpacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), barDiameterM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), plateSideM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), initialPrestressPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lossRelaxation: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), lossCreep: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), lossMoisture: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), barResistancePa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), shearStressPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), compressionPerpendicularPa: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wheelLoadN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), wheelContactM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
export const parseConnectionAction: NormWireReader<ConnectionAction> = normWireObject<ConnectionAction>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseActionKind)), category: normWireRequired(normWireRef(() => parseImposedCategory)), loadDuration: normWireRequired(normWireRef(() => parseLoadDurationClass)), fKN: normWireRequired(normWireNumber) });
export const parseStrengthClass: NormWireReader<StrengthClass> = normWireLiteral("c14", "c16", "c18", "c20", "c22", "c24", "c27", "c30", "c35", "c40", "c45", "c50", "d18", "d24", "d30", "d35", "d40", "d50", "d60", "d70", "gl20h", "gl22h", "gl24h", "gl26h", "gl28h", "gl30h", "gl32h", "gl20c", "gl22c", "gl24c", "gl26c", "gl28c", "gl30c", "gl32c", "lvl32", "clt100", "t14", "t22", "t30");
export const parseTimberMember: NormWireReader<TimberMember> = normWireObject<TimberMember>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), role: normWireRequired(normWireRef(() => parseMemberRole)), strengthClass: normWireRequired(normWireRef(() => parseStrengthClass)), serviceClass: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":255})), support: normWireRequired(normWireRef(() => parseSupportType)), bM: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), hM: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})), spanM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), supportLengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bearingLengthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bucklingLengthYM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bucklingLengthZM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), lateralRestraintSpacingM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), notchDepthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), notchDistanceM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), massKgPerM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), massKgPerM2: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), dampingXi: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})), fireDurationS: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeNObs: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeTLYears: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeBeta: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeA: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeB: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeCrowdPerM2: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), bridgeDeckWidthM: normWireRequired(normWireRange(normWireNumber, {"minimum":0})), actions: normWireRequired(normWireArray(normWireRef(() => parseCharacteristicAction))) });
export const parseActionKind: NormWireReader<ActionKind> = normWireLiteral("permanent", "imposed", "snow", "wind", "accidental");
export const parseImposedCategory: NormWireReader<ImposedCategory> = normWireLiteral("notImposed", "a", "b", "c", "d", "e", "f", "g", "h", "snowLow", "snowHigh");
export const parseLoadDurationClass: NormWireReader<LoadDurationClass> = normWireLiteral("permanent", "long", "medium", "short", "instantaneous");
export const parseCharacteristicAction: NormWireReader<CharacteristicAction> = normWireObject<CharacteristicAction>({ id: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseActionKind)), category: normWireRequired(normWireRef(() => parseImposedCategory)), loadDuration: normWireRequired(normWireRef(() => parseLoadDurationClass)), qLineNPerM: normWireRequired(normWireNumber), fPointN: normWireRequired(normWireNumber), mKNm: normWireRequired(normWireNumber), vKN: normWireRequired(normWireNumber), nKN: normWireRequired(normWireNumber), nTKN: normWireRequired(normWireNumber), fC90KN: normWireRequired(normWireNumber) });
export const parseAnnexChoice: NormWireReader<AnnexChoice> = normWireLiteral("En", "De");
export const parseMemberRole: NormWireReader<MemberRole> = normWireLiteral("beam", "column", "floor", "bridge");
export const parseSupportType: NormWireReader<SupportType> = normWireLiteral("simplySupported", "cantilever", "continuousTwoSpan");
export const parseLaminationProduct: NormWireReader<LaminationProduct> = normWireLiteral("solid", "glulam");
export const parsePrestressBarProduct: NormWireReader<PrestressBarProduct> = normWireLiteral("threaded-bar", "smooth-bar");
export const parseTaperKind: NormWireReader<TaperKind> = normWireLiteral("single-tapered", "double-tapered", "curved", "pitched-cambered");
export const parseTensionSide: NormWireReader<TensionSide> = normWireLiteral("tension", "compression");
export const parseCutoutKind: NormWireReader<CutoutKind> = normWireLiteral("notch", "hole");
export const parseCutoutFace: NormWireReader<CutoutFace> = normWireLiteral("bottom", "top");
export const parseDiaphragmKind: NormWireReader<DiaphragmKind> = normWireLiteral("wall", "floor", "roof");
export const parseDiaphragmMethod: NormWireReader<DiaphragmMethod> = normWireLiteral("method-a", "method-b");
export const parseTrussKind: NormWireReader<TrussKind> = normWireLiteral("warren", "pratt", "howe", "king-post");
export const parseBracingProduct: NormWireReader<BracingProduct> = normWireLiteral("solid", "engineered");
export const parseBracingKind: NormWireReader<BracingKind> = normWireLiteral("plan-bracing", "bridging", "elastic-restraint");
export const parseLayerOrientation: NormWireReader<LayerOrientation> = normWireLiteral("longitudinal", "transverse");
export const parseCaseNumber: NormWireReader<CaseNumber> = normWireObject<CaseNumber>({ id: normWireRequired(normWireString), value: normWireRequired(normWireNumber) });
export const parseCaseText: NormWireReader<CaseText> = normWireObject<CaseText>({ id: normWireRequired(normWireString), value: normWireRequired(normWireString) });
export const parseCaseRow: NormWireReader<CaseRow> = normWireObject<CaseRow>({ id: normWireRequired(normWireString), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), entryId: normWireRequired(normWireString), numbers: normWireRequired(normWireArray(normWireRef(() => parseCaseNumber))), texts: normWireRequired(normWireArray(normWireRef(() => parseCaseText))) });
