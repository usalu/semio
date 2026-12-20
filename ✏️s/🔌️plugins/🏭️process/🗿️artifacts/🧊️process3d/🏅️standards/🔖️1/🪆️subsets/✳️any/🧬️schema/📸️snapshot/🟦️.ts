/** 🏭️ Canonical Process3d snapshot and lossless native scalar words. */
import { type Binary64, parseBinary64 } from "@semio-tech/framework/value/ieee754";
import artifact from "../🔣️.json" with { type: "json" };

export type { Binary64 };

type Shape = {
  $ref?: string;
  type?: "number" | "string" | "boolean" | "object" | "array";
  const?: unknown;
  enum?: readonly unknown[];
  oneOf?: readonly Shape[];
  required?: readonly string[];
  properties?: Readonly<Record<string, Shape>>;
  items?: Shape;
  minItems?: number;
  maxItems?: number;
};

const definitions = artifact.$defs as Readonly<Record<string, Shape>>;
const referencePrefix = "#/$defs/";

/** 🛂️ Reads a native record before traversing its authored fields. */
export function processRecord(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("Process3d object required");
  return value as Record<string, unknown>;
}

/** 🔤️ Refuses unpaired UTF-16 surrogates in native text. */
export function processText(value: unknown): string {
  if (typeof value !== "string") throw Error("Process3d text required");
  for (let index = 0; index < value.length; index++) {
    const code = value.charCodeAt(index);
    if (code >= 0xd800 && code <= 0xdbff) {
      const low = value.charCodeAt(++index);
      if (!(low >= 0xdc00 && low <= 0xdfff)) throw Error("Process3d invalid Unicode");
    } else if (code >= 0xdc00 && code <= 0xdfff) throw Error("Process3d invalid Unicode");
  }
  return value;
}

/** 🧾️ Reads an ordered native collection. */
export function processArray(value: unknown): unknown[] {
  if (!Array.isArray(value)) throw Error("Process3d ordered list required");
  return value;
}

function readShape(shape: Shape, value: unknown): unknown {
  if (shape.$ref !== undefined) {
    const definition = shape.$ref.startsWith(referencePrefix) ? definitions[shape.$ref.slice(referencePrefix.length)] : undefined;
    if (!definition) throw Error("Unknown Process3d schema reference");
    return readShape(definition, value);
  }
  if (shape.oneOf) {
    const record = processRecord(value);
    const alternatives = shape.oneOf.filter(member => {
      const tags = Object.entries(member.properties ?? {}).filter(([, field]) => field.const !== undefined);
      return tags.length > 0 && tags.every(([key, field]) => Object.hasOwn(record, key) && field.const === record[key]);
    });
    if (alternatives.length !== 1) throw Error("Process3d unknown variant");
    return readShape(alternatives[0]!, record);
  }
  if (shape.const !== undefined || shape.enum) {
    if (shape.const !== undefined ? value !== shape.const : !shape.enum!.includes(value)) throw Error("Process3d invalid discriminator");
    return value;
  }
  switch (shape.type) {
    case "number": return parseBinary64(value);
    case "string": return processText(value);
    case "boolean": {
      if (typeof value !== "boolean") throw Error("Process3d boolean required");
      return value;
    }
    case "array": {
      const list = processArray(value);
      const item = shape.items;
      if (!item || list.length < (shape.minItems ?? 0) || list.length > (shape.maxItems ?? Infinity)) throw Error("Process3d invalid list extent");
      return list.map(member => readShape(item, member));
    }
    case "object": {
      const record = processRecord(value);
      const fields = shape.properties ?? {};
      if (Object.keys(record).some(key => !Object.hasOwn(fields, key))) throw Error("Process3d unknown field");
      if (shape.required?.some(key => !Object.hasOwn(record, key) || record[key] === undefined)) throw Error("Process3d required field missing");
      return Object.fromEntries(Object.entries(fields).filter(([key]) => Object.hasOwn(record, key) && record[key] !== undefined)
        .map(([key, field]) => [key, readShape(field, record[key])]));
    }
    default: throw Error("Unsupported Process3d schema shape");
  }
}

function parser<T>(name: keyof typeof artifact.$defs): (value: unknown) => T {
  return value => readShape(definitions[name]!, value) as T;
}

export const parseArtifactChildHandle = parser<ArtifactChildHandle>("ArtifactChildHandle");
export const parseProcess3dPose = parser<Process3dPose>("Process3dPose");
export const parseProcess3dWorkingSolid = parser<Process3dWorkingSolid>("Process3dWorkingSolid");
export const parseProcess3dMeasureRecipe = parser<Process3dMeasureRecipe>("Process3dMeasureRecipe");
export const parseProcess3dCapabilityRule = parser<Process3dCapabilityRule>("Process3dCapabilityRule");
export const parseProcess3dCapability = parser<Process3dCapability>("Process3dCapability");
export const parseProcess3dWorkshopMachine = parser<Process3dWorkshopMachine>("Process3dWorkshopMachine");
export const parseProcess3dWorkshop = parser<Process3dWorkshop>("Process3dWorkshop");
export const parseProcess3dStock = parser<Process3dStock>("Process3dStock");
export const parseProcess3dStepOrigin = parser<Process3dStepOrigin>("Process3dStepOrigin");
export const parseProcess3dMeasure = parser<Process3dMeasure>("Process3dMeasure");
export const parseProcess3dStep = parser<Process3dStep>("Process3dStep");

/** 📦️ Reads the exact native artifact without converting IEEE 754 words to JavaScript numbers. */
export function parseProcess3dSnapshot(value: unknown): Process3dSnapshot {
  return readShape(artifact as Shape, value) as Process3dSnapshot;
}

export type StockQuantity = Process3dStockQuantity;

export type Binary64Word = Binary64;

export interface Process3dPose {
  position: [Binary64, Binary64, Binary64];
  axis: [Binary64, Binary64, Binary64];
  angle: Binary64;
}

export interface Process3dCatalogText {
  en: string;
  de: string;
}

export type Process3dStockQuantity = "width" | "depth" | "height" | "maxDimension" | "minDimension";

export type Process3dParameterUnit = "length" | "angle" | "count" | "ratio" | "duration" | "speed" | "frequency" | "pressure" | "force" | "mass" | "volumeFlow";

export type Process3dPlacementQuantity = "edgeDistance";

export type Process3dComparison = "atLeast" | "atMost";

export type Process3dRuleSeverity = "error" | "warning";

export type Process3dRuleOperand = { operand: "stock"; quantity: Process3dStockQuantity }
  | { operand: "parameter"; id: string }
  | { operand: "placement"; quantity: Process3dPlacementQuantity }
  | { operand: "constant"; value: Binary64 };

export interface Process3dCapabilityRule {
  id: string;
  left: Process3dRuleOperand;
  comparison: Process3dComparison;
  right: Process3dRuleOperand;
  factor: Binary64;
  margin: Binary64;
  severity: Process3dRuleSeverity;
  message: Process3dCatalogText;
}

export type Process3dMeasureRecipe = { recipe: "discCut"; diameter: string; kerf: string; orientation: { kind: "axial" }
  | { kind: "edgeOn" }
  | { kind: "bevel"; angle: string }
  | { kind: "miter"; angle: string } }
  | { recipe: "bladeCut"; kerf: string; length: string; depth: string }
  | { recipe: "pocketCut"; diameter: string; depth: string }
  | { recipe: "countersinkCut"; bore: string; cutter: string; depth: string; angle: string }
  | { recipe: "slotCut"; width: string; length: string; depth: string }
  | { recipe: "sphereCut"; radius: string }
  | { recipe: "boreDrill"; radius: string; depth: string }
  | { recipe: "cylinderAttach"; radius: string; length: string }
  | { recipe: "boxAttach"; width: string; depth: string; height: string }
  | { recipe: "toolChange"; toolIndex: string; probeRadius: string; flangeOffset: string; changeTime: string; reach: string }
  | { recipe: "sphereAttach"; radius: string }
  | { recipe: "wetCure"; duration: string; width: string; depth: string }
  | { recipe: "routedPass"; diameter: string; depth: string }
  | { recipe: "vibrateConcrete"; needleRadius: string; needleLength: string; immersionDepth: string; actionRadius: string; duration: string }
  | { recipe: "shearSheet"; gap: string; length: string; maxThickness: string; rake: string }
  | { recipe: "airBend"; dieOpening: string; bendLength: string; maxStroke: string; bendRadius: string; bendAngle: string; maxThickness: string; tableLength: string }
  | { recipe: "bandSawCurve"; kerf: string; bladeWidth: string; minimumRadius: string; throatDepth: string; maxCutHeight: string }
  | { recipe: "annularDrill"; diameter: string; wallThickness: string; strokeDepth: string; requiredMaterial: "concrete" | "mildSteel" }
  | { recipe: "throughProfile"; process: "plasma" | "fiberLaser" | "oxyFuel" | "abrasiveWaterjet"; edgeStart: boolean; kerf: string; nozzleDiameter: string; standoff: string; maxStandoff: string; maxThickness: string; maxLength: string }
  | { recipe: "spotWeld"; electrodeRadius: string; nuggetRadius: string; lowerPenetration: string; upperPenetration: string; stroke: string; maxStack: string; throatReach: string }
  | { recipe: "blindRivet"; shankRadius: string; bodyLength: string; minGrip: string; maxGrip: string; minRadialClearance: string; maxRadialClearance: string; headRadius: string; headHeight: string; upsetRadius: string; upsetHeight: string; noseRadius: string; noseLength: string; mandrelRadius: string }
  | { recipe: "twistDrill"; radius: string; pointAngle: string; flutedDepth: string; stroke: string; boreDepth: string; remainingWeb: string; clearance: string; through: boolean; requiredMaterial: "mildSteel" | "timber" }
  | { recipe: "dadoCut"; radius: string; width: string; exposure: string; remainingWeb: string; travel: string }
  | { recipe: "plungeGroove"; radius: string; kerf: string; depth: string; minWeb: string; travel: string }
  | { recipe: "horizontalBandCrosscut"; kerf: string; bladeWidth: string; throatDepth: string; maxCutHeight: string; minimumClampLength: string; minimumOffcutLength: string; approachClearance: string }
  | { recipe: "chainBarCrosscut"; family: "timber" | "diamondConcrete"; kerf: string; barLength: string; maxCutDepth: string; barWidth: string; noseRadius: string; upperClearance: string; lowerClearance: string; housing: [string, string, string]; handle: [string, string, string] }
  | { recipe: "diamondWireCrosscut"; wireDiameter: string; wireSpan: string; maxSection: string; guideOffset: string; returnOffset: string; approachClearance: string; exitClearance: string; guidePitchRadius: string; drivePitchRadius: string; guideWidth: string; driveWidth: string; sideClearance: string; railHalfWidth: string; driveHousing: [string, string, string] }
  | { recipe: "coldSawCrosscut"; bladeRadius: string; kerf: string; armLength: string; spindleRadius: string; spindleWidth: string; guardWidth: string; guardHeight: string; armWidth: string; maxWidth: string; maxHeight: string; minClampLength: string; minOffcutLength: string; viseClearance: string; jawThickness: string; jawLength: string; slotWidth: string; slotClearance: string; pivotHeight: string; pivotOffsetX: string; startAngle: string; endAngle: string; pivotSize: [string, string, string]; slotX: [string, string] }
  | { recipe: "tableRip"; radius: string; kerf: string; exposure: string; maximumCutHeight: string; fenceCapacity: string; maxTravel: string; minimumStrip: string; knifeThickness: string; knifeGap: string; knifeLength: string; guardClearance: string; guardThickness: string; fenceThickness: string; slotLength: string; slotWidth: string; slotClearance: string; knifeHeight: string; tableLength: string; tableWidth: string }
  | { recipe: "circularCrosscut"; radius: string; kerf: string; exposure: string; travel: string; minSide: string; shoeLength: string; shoeWidth: string; shoeThickness: string; slotLength: string; slotWidth: string; guardThickness: string; guardStartZ: string; guardHalfWidth: string; minShoeBearing: string; tilt: string; motorSize: [string, string, string]; motorOffset: [string, string, string] }
  | { recipe: "slidingMiter"; radius: string; kerf: string; maxCutDepth: string; maxCutWidth: string; maxMiterAngle: string; slideTravel: string; armLength: string; pivotHeight: string; lowerAngle: string; raiseAngle: string; minClamp: string; minOffcut: string; bladeClearance: string; guardThickness: string; guardClearance: string; fenceThickness: string; fenceHeight: string; clampSize: [string, string, string]; armWidth: string; bedLength: string; bedWidth: string; slotLength: string; slotWidth: string; slotClearance: string; fenceOpening: string }
  | { recipe: "thicknesserPass"; radius: string; width: string; depth: string; travel: string; remainingWeb: string; maximumDepth: string; bedHalfWidth: string; baseSupport: string; rollerOffsets: [string, string]; rollerRadius: string; rollerWidth: string; rollerTravel: string; hoodClearance: string; hoodHeight: string; hoodWidth: string; hoodLength: string }
  | { recipe: "jointerPass"; radius: string; width: string; depth: string; travel: string; remainingWeb: string; maximumDepth: string; bedHalfWidth: string; tableClearance: string; tableLengths: [string, string]; minimumSupport: string; fenceThickness: string; fenceHeight: string; guardOverhang: string; guardHeight: string; guardLength: string }
  | { recipe: "orbitalSand"; requiredMaterial: "timber"; padRadius: string; orbitRadius: string; abrasionDepth: string; minRemaining: string; rowPitch: string; headRadius: string; headHeight: string; grit: string; grainAngle: string; orbitHz: string; feedSpeed: string }
  | { recipe: "pocketJigDrill"; angle: string; pocketRadius: string; pilotRadius: string; shoulderDepth: string; stopDepth: string; web: string; guideInside: string; guideOutside: string; guideNear: string; guideLength: string; collarRadius: string; collarLength: string; padSpacing: string; padHalfWidth: string; padHalfLength: string; padOffset: string; padHeight: string; minimumStock: string }
  | { recipe: "wallSawPanel"; bladeRadius: string; kerf: string; maxCutDepth: string; exposure: string; railLength: string; railOffset: string; railWidth: string; railStandOff: string; carriageWidth: string; carriageDepth: string; carriageHeight: string; guardWidth: string; guardClearance: string; guardThickness: string; spindleRadius: string; minimumSide: string; bracketOffset: string; bracketWidth: string; bracketHeight: string; minimumSupportWidth: string; minimumSupportHeight: string }
  | { recipe: "diamondPowerCrosscut"; radius: string; kerf: string; exposure: string; maxDepth: string; maxTravel: string; minSide: string; guardHalfWidth: string; guardThickness: string; guardStartZ: string; headSize: [string, string, string]; headOffset: [string, string, string]; handleSize: [string, string, string]; handleOffset: [string, string, string]; supportClearance: string; minSupport: string }
  | { recipe: "palletizeLayer"; workcellWidth: string; workcellDepth: string; workcellHeight: string; minimumLift: string; maximumOpening: string; jawThickness: string; jawLength: string; jawElevation: string; jawHeight: string; releaseGap: string; headHalfWidth: string; headHalfDepth: string; headHeight: string; headClearance: string; maximumMass: string; maximumStack: string; clearance: string }
  | { recipe: "forstnerBore"; radius: string; flatDepth: string; spurRadius: string; spurDepth: string; clearance: string; quillTravel: string; projection: string; chuckRadius: string; chuckHeight: string; edgeWeb: string; bottomWeb: string }
  | { recipe: "angleGrinderParting"; wheelRadius: string; kerf: string; maxCutDepth: string; exposure: string; maxTravel: string; minClamp: string; minOffcut: string; approachClearance: string; guardThickness: string; guardHalfWidth: string; spindleRadius: string; spindleReach: string; bodySize: [string, string, string]; bodyOffset: [string, string, string]; handleSize: [string, string, string]; handleOffset: [string, string, string]; clampLength: string; clampHeight: string; clampOverhang: string }
  | { recipe: "biscuitJoinerSlot"; radius: string; thickness: string; depth: string; travel: string; approach: string; edgeWeb: string; bottomWeb: string; guardWidth: string; guardDepth: string; guardHeight: string; fenceWidth: string; fenceDepth: string; fenceHeight: string }
  | { recipe: "pillarCounterbore"; diameter: string; depth: string; pilotRadius: string; pilotLength: string; usableFlute: string; stroke: string; approach: string; headRadius: string; headHeight: string; headBottomOffset: string; minWeb: string; minEdge: string }
  | { recipe: "wallChaserTwinKerf"; width: string; length: string; depth: string; radius: string; kerf: string; maxDepth: string; feedTravel: string; edgeWeb: string; bottomWeb: string; shoeLength: string; shoeWidth: string; shoeOffset: string; guardWidth: string; guardHeight: string; motorSize: [string, string, string]; motorOffset: [string, string, string]; dustSize: [string, string, string]; dustOffset: [string, string, string] }
  | { recipe: "hollowChiselMortise"; width: string; length: string; depth: string; chiselSide: string; chiselInner: string; chiselLength: string; augerDiameter: string; augerLength: string; pilotInset: string; tipHeight: string; stroke: string; approach: string; indexTravel: string; minWeb: string; minEdge: string; headSize: [string, string, string]; headBottomOffset: string }
  | { recipe: "curingCompoundSpray"; width: string; length: string; film: string; delay: string; standoff: string; fan: string; flow: string; speed: string; efficiency: string; nozzleRadius: string; chassisSize: [string, string, string]; traverse: string }
  | { recipe: "floorSawCrosscut"; radius: string; kerf: string; maxDepth: string; exposure: string; exitClearance: string; feedTravel: string; minimumSide: string; guardWidth: string; guardHeight: string; axleRadius: string; axleReach: string; wheelRadius: string; wheelWidth: string; wheelTrack: string; wheelbase: string; motorSize: [string, string, string]; motorOffset: [string, string, string] }
  | { recipe: "screwGunDrive"; shaftRadius: string; length: string; tipLength: string; headRadius: string; headDepth: string; socketRadius: string; socketDepth: string; bitRadius: string; bitEngagement: string; bitLength: string; noseRadius: string; noseLength: string; approach: string; bodySize: [string, string, string]; bodyOffset: [string, string, string]; handleSize: [string, string, string]; handleOffset: [string, string, string]; minWeb: string; minEdge: string }
  | { recipe: "cncRouterSlotRoute"; width: string; length: string; depth: string; bedWidth: string; bedDepth: string; fluteLength: string; stroke: string; approach: string; feedTravel: string; minimumWeb: string; minimumEdge: string; spindleRadius: string; spindleHeight: string; spindleBottomOffset: string; headSize: [string, string, string]; headOffset: [string, string, string]; cupRadius: string }
  | { recipe: "nailGunContact"; radius: string; length: string; tipLength: string; headRadius: string; headHeight: string; noseRadius: string; noseOpeningRadius: string; noseHeight: string; contactTravel: string; approach: string; minimumEdge: string; minimumBottomWeb: string; bodySize: [string, string, string]; bodyOffset: [string, string, string]; handleSize: [string, string, string]; handleOffset: [string, string, string]; magazineSize: [string, string, string]; magazineOffset: [string, string, string] }
  | { recipe: "rotaryHammerAnchorBore"; radius: string; depth: string; tipLength: string; maxDrillDepth: string; usableBitLength: string; stopDepth: string; approach: string; minimumWeb: string; minimumEdge: string; collarRadius: string; collarHeight: string; guardRadius: string; guardHeight: string; bodySize: [string, string, string]; bodyOffset: [string, string, string] };

export interface Process3dCapabilityParameter {
  id: string;
  label: Process3dCatalogText;
  value: Binary64;
  unit: Process3dParameterUnit;
  min: Binary64;
  max: Binary64;
  step: Binary64;
}

export interface Process3dCapabilityDuration {
  setupSeconds: Binary64;
  secondsPerCubicMeter: Binary64;
}

export interface Process3dCapability {
  id: string;
  label: Process3dCatalogText;
  description: Process3dCatalogText;
  iconId: string;
  recipe: Process3dMeasureRecipe;
  parameters: Process3dCapabilityParameter[];
  rules: Process3dCapabilityRule[];
  duration: Process3dCapabilityDuration;
}

export interface Process3dWorkshopMachine {
  id: string;
  label: Process3dCatalogText;
  description: Process3dCatalogText;
  iconId: string;
  catalogId?: string;
  capabilities: Process3dCapability[];
}

export interface Process3dWorkshop {
  machines: Process3dWorkshopMachine[];
}

export type Process3dWorkingSolid = { kind: "box"; width: Binary64; depth: Binary64; height: Binary64 }
  | { kind: "cylinder"; radius: Binary64; height: Binary64 }
  | { kind: "frustum"; bottomRadius: Binary64; topRadius: Binary64; height: Binary64 }
  | { kind: "sphere"; radius: Binary64 }
  | { kind: "importedMesh"; meshUrl: string }
  | { kind: "importedSolid"; brepPack: string }
  | { kind: "reference"; referenceId: string };

export interface Process3dStock {
  id: string;
  label: string;
  solid: Process3dWorkingSolid;
  pose: Process3dPose;
  material?: "concrete" | "freshConcrete" | "mildSteel" | "timber";
}

export interface Process3dStepOrigin {
  machineId: string;
  capabilityId: string;
}

export type Process3dMeasure = { measure: "cut"; tool: Process3dWorkingSolid; pose: Process3dPose }
  | { measure: "toolChange"; toolIndex: Binary64; probeRadius: Binary64; flangeOffset: Binary64; changeSeconds: Binary64; reach: Binary64; pose: Process3dPose }
  | { measure: "countersink"; boreRadius: Binary64; topRadius: Binary64; depth: Binary64; pose: Process3dPose }
  | { measure: "drill"; radius: Binary64; depth: Binary64; pose: Process3dPose }
  | { measure: "attach"; component: Process3dWorkingSolid; pose: Process3dPose }
  | { measure: "wetCure"; durationSeconds: Binary64; blanketWidth: Binary64; blanketDepth: Binary64; pose: Process3dPose }
  | { measure: "routedPass"; diameter: Binary64; depth: Binary64; path: [[Binary64, Binary64], [Binary64, Binary64]]; pose: Process3dPose }
  | { measure: "vibrateConcrete"; needleRadius: Binary64; needleLength: Binary64; immersionDepth: Binary64; actionRadius: Binary64; durationSeconds: Binary64; pose: Process3dPose }
  | { measure: "shearSheet"; gap: Binary64; length: Binary64; maxThickness: Binary64; rake: Binary64; pose: Process3dPose }
  | { measure: "airBend"; dieOpening: Binary64; bendLength: Binary64; maxStroke: Binary64; bendRadius: Binary64; bendAngle: Binary64; maxThickness: Binary64; tableLength: Binary64; pose: Process3dPose }
  | { measure: "bandSawCurve"; kerf: Binary64; bladeWidth: Binary64; minimumRadius: Binary64; throatDepth: Binary64; maxCutHeight: Binary64; pose: Process3dPose; path: [[Binary64, Binary64], [Binary64, Binary64], [Binary64, Binary64]] }
  | { measure: "annularDrill"; outerRadius: Binary64; wallThickness: Binary64; strokeDepth: Binary64; requiredMaterial: "concrete" | "mildSteel"; pose: Process3dPose }
  | { measure: "throughProfile"; process: "plasma" | "fiberLaser" | "oxyFuel" | "abrasiveWaterjet"; edgeStart: boolean; kerf: Binary64; nozzleDiameter: Binary64; standoff: Binary64; maxStandoff: Binary64; maxThickness: Binary64; maxLength: Binary64; pose: Process3dPose; path: [[Binary64, Binary64], [Binary64, Binary64]] }
  | { measure: "placeMember"; width: Binary64; depth: Binary64; height: Binary64; material: "concrete" | "freshConcrete" | "mildSteel" | "timber"; pose: Process3dPose }
  | { measure: "spotWeld"; lowerInput: string; electrodeRadius: Binary64; nuggetRadius: Binary64; lowerPenetration: Binary64; upperPenetration: Binary64; stroke: Binary64; maxStack: Binary64; throatReach: Binary64; pose: Process3dPose }
  | { measure: "blindRivet"; lowerInput: string; shankRadius: Binary64; bodyLength: Binary64; minGrip: Binary64; maxGrip: Binary64; minRadialClearance: Binary64; maxRadialClearance: Binary64; headRadius: Binary64; headHeight: Binary64; upsetRadius: Binary64; upsetHeight: Binary64; noseRadius: Binary64; noseLength: Binary64; mandrelRadius: Binary64; pose: Process3dPose }
  | { measure: "twistDrill"; radius: Binary64; pointAngle: Binary64; flutedDepth: Binary64; stroke: Binary64; boreDepth: Binary64; remainingWeb: Binary64; clearance: Binary64; through: boolean; requiredMaterial: "mildSteel" | "timber"; pose: Process3dPose }
  | { measure: "moveMember"; offset: [Binary64, Binary64, Binary64] }
  | { measure: "dadoCut"; radius: Binary64; width: Binary64; exposure: Binary64; remainingWeb: Binary64; travel: Binary64; feed: [Binary64, Binary64]; fence: Binary64 }
  | { measure: "plungeGroove"; radius: Binary64; kerf: Binary64; depth: Binary64; minWeb: Binary64; travel: Binary64; start: [Binary64, Binary64, Binary64]; end: [Binary64, Binary64, Binary64] }
  | { measure: "horizontalBandCrosscut"; kerf: Binary64; bladeWidth: Binary64; throatDepth: Binary64; maxCutHeight: Binary64; minimumClampLength: Binary64; minimumOffcutLength: Binary64; approachClearance: Binary64; station: Binary64 }
  | { measure: "chainBarCrosscut"; family: "timber" | "diamondConcrete"; kerf: Binary64; barLength: Binary64; maxCutDepth: Binary64; barWidth: Binary64; noseRadius: Binary64; upperClearance: Binary64; lowerClearance: Binary64; housing: [Binary64, Binary64, Binary64]; handle: [Binary64, Binary64, Binary64]; station: Binary64; feed: [Binary64, Binary64] }
  | { measure: "diamondWireCrosscut"; wireDiameter: Binary64; wireSpan: Binary64; maxSection: Binary64; guideOffset: Binary64; returnOffset: Binary64; approachClearance: Binary64; exitClearance: Binary64; guidePitchRadius: Binary64; drivePitchRadius: Binary64; guideWidth: Binary64; driveWidth: Binary64; sideClearance: Binary64; railHalfWidth: Binary64; driveHousing: [Binary64, Binary64, Binary64]; station: Binary64 }
  | { measure: "coldSawCrosscut"; bladeRadius: Binary64; kerf: Binary64; armLength: Binary64; spindleRadius: Binary64; spindleWidth: Binary64; guardWidth: Binary64; guardHeight: Binary64; armWidth: Binary64; maxWidth: Binary64; maxHeight: Binary64; minClampLength: Binary64; minOffcutLength: Binary64; viseClearance: Binary64; jawThickness: Binary64; jawLength: Binary64; slotWidth: Binary64; slotClearance: Binary64; pivotHeight: Binary64; pivotOffsetX: Binary64; startAngle: Binary64; endAngle: Binary64; pivotSize: [Binary64, Binary64, Binary64]; slotX: [Binary64, Binary64]; station: Binary64 }
  | { measure: "tableRip"; radius: Binary64; kerf: Binary64; exposure: Binary64; maximumCutHeight: Binary64; fenceCapacity: Binary64; maxTravel: Binary64; minimumStrip: Binary64; knifeThickness: Binary64; knifeGap: Binary64; knifeLength: Binary64; guardClearance: Binary64; guardThickness: Binary64; fenceThickness: Binary64; slotLength: Binary64; slotWidth: Binary64; slotClearance: Binary64; knifeHeight: Binary64; tableLength: Binary64; tableWidth: Binary64; station: Binary64; fence: Binary64; feed: [Binary64, Binary64] }
  | { measure: "circularCrosscut"; radius: Binary64; kerf: Binary64; exposure: Binary64; travel: Binary64; minSide: Binary64; shoeLength: Binary64; shoeWidth: Binary64; shoeThickness: Binary64; slotLength: Binary64; slotWidth: Binary64; guardThickness: Binary64; guardStartZ: Binary64; guardHalfWidth: Binary64; minShoeBearing: Binary64; tilt: Binary64; motorSize: [Binary64, Binary64, Binary64]; motorOffset: [Binary64, Binary64, Binary64]; station: Binary64; feed: [Binary64, Binary64] }
  | { measure: "slidingMiter"; radius: Binary64; kerf: Binary64; maxCutDepth: Binary64; maxCutWidth: Binary64; maxMiterAngle: Binary64; slideTravel: Binary64; armLength: Binary64; pivotHeight: Binary64; lowerAngle: Binary64; raiseAngle: Binary64; minClamp: Binary64; minOffcut: Binary64; bladeClearance: Binary64; guardThickness: Binary64; guardClearance: Binary64; fenceThickness: Binary64; fenceHeight: Binary64; clampSize: [Binary64, Binary64, Binary64]; armWidth: Binary64; bedLength: Binary64; bedWidth: Binary64; slotLength: Binary64; slotWidth: Binary64; slotClearance: Binary64; fenceOpening: Binary64; station: Binary64; fence: Binary64; angle: Binary64; feed: [Binary64, Binary64] }
  | { measure: "thicknesserPass"; radius: Binary64; width: Binary64; depth: Binary64; travel: Binary64; remainingWeb: Binary64; maximumDepth: Binary64; axisX: Binary64; bedHalfWidth: Binary64; baseSupport: Binary64; rollerOffsets: [Binary64, Binary64]; rollerRadius: Binary64; rollerWidth: Binary64; rollerTravel: Binary64; hoodClearance: Binary64; hoodHeight: Binary64; hoodWidth: Binary64; hoodLength: Binary64; feed: [Binary64, Binary64] }
  | { measure: "jointerPass"; radius: Binary64; width: Binary64; depth: Binary64; travel: Binary64; remainingWeb: Binary64; maximumDepth: Binary64; axisX: Binary64; bedHalfWidth: Binary64; tableClearance: Binary64; tableLengths: [Binary64, Binary64]; minimumSupport: Binary64; fenceX: Binary64; fenceThickness: Binary64; fenceHeight: Binary64; guardOverhang: Binary64; guardHeight: Binary64; guardLength: Binary64; feed: [Binary64, Binary64] }
  | { measure: "orbitalSand"; padRadius: Binary64; orbitRadius: Binary64; abrasionDepth: Binary64; minRemaining: Binary64; rowPitch: Binary64; headRadius: Binary64; headHeight: Binary64; grit: Binary64; grainAngle: Binary64; orbitHz: Binary64; feedSpeed: Binary64; hold: { centers: [[Binary64, Binary64], [Binary64, Binary64]]; cupRadius: Binary64; pressureDelta: Binary64; friction: Binary64; lateralLoad: Binary64; upwardLoad: Binary64; safetyFactor: Binary64 }; coverage: [[Binary64, Binary64], [Binary64, Binary64]] }
  | { measure: "pocketJigDrill"; angle: Binary64; pocketRadius: Binary64; pilotRadius: Binary64; shoulderDepth: Binary64; stopDepth: Binary64; web: Binary64; guideInside: Binary64; guideOutside: Binary64; guideNear: Binary64; guideLength: Binary64; collarRadius: Binary64; collarLength: Binary64; padSpacing: Binary64; padHalfWidth: Binary64; padHalfLength: Binary64; padOffset: Binary64; padHeight: Binary64; minimumStock: Binary64; entry: [Binary64, Binary64, Binary64] }
  | { measure: "wallSawPanel"; bladeRadius: Binary64; kerf: Binary64; maxCutDepth: Binary64; exposure: Binary64; railLength: Binary64; railOffset: Binary64; railWidth: Binary64; railStandOff: Binary64; carriageWidth: Binary64; carriageDepth: Binary64; carriageHeight: Binary64; guardWidth: Binary64; guardClearance: Binary64; guardThickness: Binary64; spindleRadius: Binary64; minimumSide: Binary64; bracketOffset: Binary64; bracketWidth: Binary64; bracketHeight: Binary64; minimumSupportWidth: Binary64; minimumSupportHeight: Binary64; front: Binary64; station: Binary64; feed: [Binary64, Binary64]; rail: [Binary64, Binary64]; anchors: [Binary64, Binary64]; leftSupportMin: [Binary64, Binary64, Binary64]; leftSupportMax: [Binary64, Binary64, Binary64]; rightSupportMin: [Binary64, Binary64, Binary64]; rightSupportMax: [Binary64, Binary64, Binary64] }
  | { measure: "diamondPowerCrosscut"; radius: Binary64; kerf: Binary64; exposure: Binary64; maxDepth: Binary64; maxTravel: Binary64; minSide: Binary64; guardHalfWidth: Binary64; guardThickness: Binary64; guardStartZ: Binary64; headSize: [Binary64, Binary64, Binary64]; headOffset: [Binary64, Binary64, Binary64]; handleSize: [Binary64, Binary64, Binary64]; handleOffset: [Binary64, Binary64, Binary64]; supportClearance: Binary64; minSupport: Binary64; station: Binary64; feed: [Binary64, Binary64]; supports: [[[Binary64, Binary64, Binary64], [Binary64, Binary64, Binary64]], [[Binary64, Binary64, Binary64], [Binary64, Binary64, Binary64]]] }
  | { measure: "palletizeLayer"; workcellWidth: Binary64; workcellDepth: Binary64; workcellHeight: Binary64; minimumLift: Binary64; maximumOpening: Binary64; jawThickness: Binary64; jawLength: Binary64; jawElevation: Binary64; jawHeight: Binary64; releaseGap: Binary64; headHalfWidth: Binary64; headHalfDepth: Binary64; headHeight: Binary64; headClearance: Binary64; maximumMass: Binary64; maximumStack: Binary64; clearance: Binary64; payloadMass: Binary64; liftZ: Binary64; station: [Binary64, Binary64]; workcellOrigin: [Binary64, Binary64, Binary64]; pickupBed: string; destinationPallet: string }
  | { measure: "forstnerBore"; radius: Binary64; flatDepth: Binary64; spurRadius: Binary64; spurDepth: Binary64; clearance: Binary64; quillTravel: Binary64; projection: Binary64; chuckRadius: Binary64; chuckHeight: Binary64; edgeWeb: Binary64; bottomWeb: Binary64; entry: [Binary64, Binary64, Binary64] }
  | { measure: "angleGrinderParting"; wheelRadius: Binary64; kerf: Binary64; maxCutDepth: Binary64; exposure: Binary64; maxTravel: Binary64; minClamp: Binary64; minOffcut: Binary64; approachClearance: Binary64; guardThickness: Binary64; guardHalfWidth: Binary64; spindleRadius: Binary64; spindleReach: Binary64; bodySize: [Binary64, Binary64, Binary64]; bodyOffset: [Binary64, Binary64, Binary64]; handleSize: [Binary64, Binary64, Binary64]; handleOffset: [Binary64, Binary64, Binary64]; clampLength: Binary64; clampHeight: Binary64; clampOverhang: Binary64; station: Binary64; feed: [Binary64, Binary64] }
  | { measure: "biscuitJoinerSlot"; radius: Binary64; thickness: Binary64; depth: Binary64; travel: Binary64; approach: Binary64; edgeWeb: Binary64; bottomWeb: Binary64; guardWidth: Binary64; guardDepth: Binary64; guardHeight: Binary64; fenceWidth: Binary64; fenceDepth: Binary64; fenceHeight: Binary64; datum: [Binary64, Binary64, Binary64] }
  | { measure: "pillarCounterbore"; diameter: Binary64; depth: Binary64; pilotRadius: Binary64; pilotLength: Binary64; usableFlute: Binary64; stroke: Binary64; approach: Binary64; headRadius: Binary64; headHeight: Binary64; headBottomOffset: Binary64; minWeb: Binary64; minEdge: Binary64; station: [Binary64, Binary64, Binary64]; tableMin: [Binary64, Binary64, Binary64]; tableMax: [Binary64, Binary64, Binary64]; clampMin: [Binary64, Binary64, Binary64]; clampMax: [Binary64, Binary64, Binary64] }
  | { measure: "wallChaserTwinKerf"; width: Binary64; length: Binary64; depth: Binary64; radius: Binary64; kerf: Binary64; maxDepth: Binary64; feedTravel: Binary64; edgeWeb: Binary64; bottomWeb: Binary64; shoeLength: Binary64; shoeWidth: Binary64; shoeOffset: Binary64; guardWidth: Binary64; guardHeight: Binary64; motorSize: [Binary64, Binary64, Binary64]; motorOffset: [Binary64, Binary64, Binary64]; dustSize: [Binary64, Binary64, Binary64]; dustOffset: [Binary64, Binary64, Binary64]; datum: [Binary64, Binary64, Binary64] }
  | { measure: "hollowChiselMortise"; width: Binary64; length: Binary64; depth: Binary64; chiselSide: Binary64; chiselInner: Binary64; chiselLength: Binary64; augerDiameter: Binary64; augerLength: Binary64; pilotInset: Binary64; tipHeight: Binary64; stroke: Binary64; approach: Binary64; indexTravel: Binary64; minWeb: Binary64; minEdge: Binary64; headSize: [Binary64, Binary64, Binary64]; headBottomOffset: Binary64; datum: [Binary64, Binary64, Binary64]; tableMin: [Binary64, Binary64, Binary64]; tableMax: [Binary64, Binary64, Binary64]; fenceMin: [Binary64, Binary64, Binary64]; fenceMax: [Binary64, Binary64, Binary64]; clampMin: [Binary64, Binary64, Binary64]; clampMax: [Binary64, Binary64, Binary64] }
  | { measure: "curingCompoundSpray"; width: Binary64; length: Binary64; film: Binary64; delay: Binary64; standoff: Binary64; fan: Binary64; flow: Binary64; speed: Binary64; efficiency: Binary64; nozzleRadius: Binary64; chassisSize: [Binary64, Binary64, Binary64]; traverse: Binary64; datum: [Binary64, Binary64, Binary64]; surfaceReady: boolean }
  | { measure: "floorSawCrosscut"; radius: Binary64; kerf: Binary64; maxDepth: Binary64; exposure: Binary64; exitClearance: Binary64; feedTravel: Binary64; minimumSide: Binary64; guardWidth: Binary64; guardHeight: Binary64; axleRadius: Binary64; axleReach: Binary64; wheelRadius: Binary64; wheelWidth: Binary64; wheelTrack: Binary64; wheelbase: Binary64; motorSize: [Binary64, Binary64, Binary64]; motorOffset: [Binary64, Binary64, Binary64]; datum: [Binary64, Binary64, Binary64]; supportLeftMin: [Binary64, Binary64]; supportLeftMax: [Binary64, Binary64]; supportRightMin: [Binary64, Binary64]; supportRightMax: [Binary64, Binary64] }
  | { measure: "screwGunDrive"; shaftRadius: Binary64; length: Binary64; tipLength: Binary64; headRadius: Binary64; headDepth: Binary64; socketRadius: Binary64; socketDepth: Binary64; bitRadius: Binary64; bitEngagement: Binary64; bitLength: Binary64; noseRadius: Binary64; noseLength: Binary64; approach: Binary64; bodySize: [Binary64, Binary64, Binary64]; bodyOffset: [Binary64, Binary64, Binary64]; handleSize: [Binary64, Binary64, Binary64]; handleOffset: [Binary64, Binary64, Binary64]; minWeb: Binary64; minEdge: Binary64; datum: [Binary64, Binary64, Binary64]; tableMin: [Binary64, Binary64, Binary64]; tableMax: [Binary64, Binary64, Binary64]; clampMin: [Binary64, Binary64, Binary64]; clampMax: [Binary64, Binary64, Binary64] }
  | { measure: "cncRouterSlotRoute"; width: Binary64; length: Binary64; depth: Binary64; bedWidth: Binary64; bedDepth: Binary64; fluteLength: Binary64; stroke: Binary64; approach: Binary64; feedTravel: Binary64; minimumWeb: Binary64; minimumEdge: Binary64; spindleRadius: Binary64; spindleHeight: Binary64; spindleBottomOffset: Binary64; headSize: [Binary64, Binary64, Binary64]; headOffset: [Binary64, Binary64, Binary64]; cupRadius: Binary64; datum: [Binary64, Binary64, Binary64]; bedMin: [Binary64, Binary64, Binary64]; bedMax: [Binary64, Binary64, Binary64]; cupOne: [Binary64, Binary64]; cupTwo: [Binary64, Binary64]; cupThree: [Binary64, Binary64]; vacuumConfirmed: boolean }
  | { measure: "nailGunContact"; radius: Binary64; length: Binary64; tipLength: Binary64; headRadius: Binary64; headHeight: Binary64; noseRadius: Binary64; noseOpeningRadius: Binary64; noseHeight: Binary64; contactTravel: Binary64; approach: Binary64; minimumEdge: Binary64; minimumBottomWeb: Binary64; bodySize: [Binary64, Binary64, Binary64]; bodyOffset: [Binary64, Binary64, Binary64]; handleSize: [Binary64, Binary64, Binary64]; handleOffset: [Binary64, Binary64, Binary64]; magazineSize: [Binary64, Binary64, Binary64]; magazineOffset: [Binary64, Binary64, Binary64]; datum: [Binary64, Binary64, Binary64]; tableMin: [Binary64, Binary64, Binary64]; tableMax: [Binary64, Binary64, Binary64]; clampMin: [Binary64, Binary64, Binary64]; clampMax: [Binary64, Binary64, Binary64]; backingInput: string; contactDepressed: boolean; triggerIntent: boolean }
  | { measure: "rotaryHammerAnchorBore"; radius: Binary64; depth: Binary64; tipLength: Binary64; maxDrillDepth: Binary64; usableBitLength: Binary64; stopDepth: Binary64; approach: Binary64; minimumWeb: Binary64; minimumEdge: Binary64; collarRadius: Binary64; collarHeight: Binary64; guardRadius: Binary64; guardHeight: Binary64; bodySize: [Binary64, Binary64, Binary64]; bodyOffset: [Binary64, Binary64, Binary64]; datum: [Binary64, Binary64, Binary64]; tableMin: [Binary64, Binary64, Binary64]; tableMax: [Binary64, Binary64, Binary64]; clampMin: [Binary64, Binary64, Binary64]; clampMax: [Binary64, Binary64, Binary64]; dustExtractionConfirmed: boolean };

export interface Process3dStep {
  id: string;
  label: string;
  input: string;
  enabled: boolean;
  origin?: Process3dStepOrigin;
  measure: Process3dMeasure;
}

export interface ArtifactDialect {
  artifactKind: string;
  standard: string;
  subset: string;
}

export interface ArtifactRef {
  artifactId: string;
  dialect: ArtifactDialect;
}

export interface ArtifactChildHandle {
  childId: string;
  target: ArtifactRef;
}

export interface Process3dSnapshot {
  workshop: Process3dWorkshop;
  stockId: string;
  stockLabel: string;
  stockPose: Process3dPose;
  stockPayload: Process3dStock;
  stockSolid: ArtifactChildHandle;
  steps: ArtifactChildHandle;
  stepPayloads: Process3dStep[];
  toolSolids: ArtifactChildHandle[];
}
