import {encodeScopedIdentity} from "@semio-tech/framework/replication";
import {parseSchemaRecord} from "@semio-tech/framework/schema/record";
import {type Binary64,parseBinary64} from "@semio-tech/framework/value/ieee754";

/** 🧬️ Fem2d snapshot schema — artifact-lane fields only. */

//#region 🔖️Entities
/** 📍️ A structural node in plan (x, y in meters). Mirrors Rust `FemNode` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemNode {
  id: string;
  x: Binary64;
  y: Binary64;
}

/** 🔒️ A DOF tag mirroring the FEM 2D degrees of freedom. Mirrors Rust `FemDof`
 * (`🗿️artifacts/◻️2d/🦀️.rs`). */
export type FemDof = "Tx" | "Ty" | "Tz" | "Rx" | "Ry" | "Rz";

/** 🔩️ A 2-node structural member — axial-only bar or axial+bending beam. Mirrors Rust `FemElement`
 * (`🗿️artifacts/◻️2d/🦀️.rs`), tagged on `kind`. */
export type FemElement =
  | { kind: "bar"; id: string; start: string; end: string; materialId: string; sectionId: string }
  | { kind: "beam"; id: string; start: string; end: string; materialId: string; sectionId: string };

/** 🧱️ An isotropic material — Young's modulus `e` (Pa), Poisson's ratio `nu`, density `rho` (kg/m3).
 * Mirrors Rust `FemMaterial` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemMaterial {
  id: string;
  name: string;
  e: Binary64;
  nu: Binary64;
  rho: Binary64;
  alpha?: Binary64;
}

/** 📏️ A cross-section — area (m2) and strong-axis moment of inertia `iy` (m4). Mirrors Rust
 * `FemSection` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemSection {
  id: string;
  name: string;
  area: Binary64;
  iy: Binary64;
}

/** 🛡️ A support: the subset of a node's DOFs restrained to zero displacement. Mirrors Rust
 * `FemSupport` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemSupport {
  id: string;
  nodeId: string;
  fixed: FemDof[];
  spring?: FemSupportSpring;
  edge?: FemSupportEdge;
}

/** 🌀️ Grounded spring stiffnesses of a support in N/m and N·m/rad, per length of line on a line support. */
export interface FemSupportSpring {
  tx: Binary64;
  ty: Binary64;
  rz: Binary64;
}

/** 🧱️ The line a support is spread over: a region edge, or the segment from the node to `endNodeId`. */
export interface FemSupportEdge {
  regionId: string;
  index: bigint;
  endNodeId: string;
}

/** 🏋️ A load — a concentrated nodal force/moment, a member UDL, or a pressure over a meshed region.
 * Mirrors Rust `FemLoad` (`🗿️artifacts/◻️2d/🦀️.rs`), tagged on `kind`. */
export type FemLoad =
  | { kind: "nodal"; id: string; nodeId: string; dof: FemDof; value: Binary64 }
  | { kind: "memberUdl"; id: string; elementId: string; wx: Binary64; wy: Binary64 }
  | { kind: "area"; id: string; regionId: string; pressure: Binary64 }
  | { kind: "edge"; id: string; regionId: string; edge: bigint; fx0: Binary64; fy0: Binary64; fx1: Binary64; fy1: Binary64 }
  | { kind: "point"; id: string; regionId: string; x: Binary64; y: Binary64; fx: Binary64; fy: Binary64 }
  | { kind: "thermal"; id: string; regionId: string; deltaT: Binary64 }
  | { kind: "memberThermal"; id: string; elementId: string; deltaT: Binary64 }
  | { kind: "prescribed"; id: string; nodeId: string; dof: FemDof; value: Binary64 };

/** 📦️ A named set of loads applied together for one analysis run, optionally including self-weight.
 * Mirrors Rust `FemLoadCase` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemLoadCase {
  id: string;
  name: string;
  loads: FemLoad[];
  selfWeight: boolean;
}

/** 🟩️ A meshed continuum region — a polygon (with optional holes) filled at solve time. Mirrors Rust
 * `FemRegion` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemRegion {
  id: string;
  name: string;
  outline: [Binary64, Binary64][];
  holes: [Binary64, Binary64][][];
  thickness: Binary64;
  materialId: string;
  meshSize: Binary64;
}

/** 🔗️ One combination term — a referenced load case id and its scale factor. Mirrors Rust
 * `FemCombinationTerm` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemCombinationTerm {
  caseId: string;
  factor: Binary64;
}

/** 🧮️ A linear combination of load cases — terms superposed at solve time. Mirrors Rust
 * `FemCombination` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemCombination {
  id: string;
  name: string;
  terms: FemCombinationTerm[];
}

/** ⚙️ Analysis settings — modal/buckling mode counts and the viewport deformation scale factor.
 * Mirrors Rust `FemAnalysisSettings` (`🗿️artifacts/◻️2d/🦀️.rs`). */
export interface FemAnalysisSettings {
  modalCount: bigint;
  bucklingCount: bigint;
  deformationScale: Binary64;
  solver?: FemSolver;
  tolerance?: Binary64;
  maxIterations?: bigint;
  preconditioner?: FemPreconditioner;
  residualLimit?: Binary64;
  eigenTolerance?: Binary64;
  eigenMaxIterations?: bigint;
  formulation?: FemFormulation;
}

/** 🔺️ Element order of the mesh. Mirrors Rust `FemElementOrder`. */
export type FemElementOrder = "linear" | "quadratic";
/** 🚨️ Singularity handling of the mesher. Mirrors Rust `FemSingularityMode`. */
export type FemSingularityMode = "off" | "detect" | "refine";
export type FemSolver = "direct" | "iterative";
export type FemPreconditioner = "jacobi" | "ssor";
export type FemFormulation = "planeStress" | "planeStrain";
export interface FemSingularitySettings { mode: FemSingularityMode; cornerAngle: Binary64; sizeRatio: Binary64; radius?: Binary64; pointLoads: boolean; pointSupports: boolean }
export interface FemAdaptiveSettings { enabled: boolean; targetError: Binary64; maxIterations: bigint; singularReach: Binary64; passGrowth: Binary64 }
/** 🎯️ Where a local mesh size applies. Mirrors Rust `FemMeshTarget`, tagged on `kind`. */
export type FemMeshTarget =
  | { kind: "node"; id: string }
  | { kind: "element"; id: string }
  | { kind: "region"; id: string }
  | { kind: "point"; at: [Binary64, Binary64] };
export interface FemMeshSize { id: string; target: FemMeshTarget; size: Binary64; radius?: Binary64 }
/** 🕸️ Meshing controls. Mirrors Rust `FemMeshSettings`. */
export interface FemMeshSettings { order: FemElementOrder; size?: Binary64; minSize: Binary64; maxSize: Binary64; growthRate: Binary64; minAngle: Binary64; maxElements: bigint; smoothingIterations: bigint; singularities: FemSingularitySettings; adaptive: FemAdaptiveSettings; sizes: FemMeshSize[] }
//#endregion 🔖️Entities

export interface Fem2dSnapshot {
  /** 🔘️ @state artifact */
  nodes: FemNode[];
  /** 🔬️ @state artifact */
  elements: FemElement[];
  /** 🗾️ @state artifact */
  regions: FemRegion[];
  /** 🪵️ @state artifact */
  materials: FemMaterial[];
  /** ✂️ @state artifact */
  sections: FemSection[];
  /** 🏗️ @state artifact */
  supports: FemSupport[];
  /** ⚖️ @state artifact */
  loadCases: FemLoadCase[];
  /** 🗃️ @state artifact */
  combinations: FemCombination[];
  /** 🔭️ @state artifact */
  analysis: FemAnalysisSettings;
  /** 🔘️ @state artifact */
  mesh?: FemMeshSettings;
}

/** 🛂️ Admit every unsigned native count without floating-point coercion. */
export function parseFemCount(value:unknown,at="$"):bigint{if(typeof value!=="bigint"||value<0n||value>18446744073709551615n)throw Error(`${at}: unsigned64 count required`);return value}
const femFem2dSnapshotGuardObject=(v:unknown,at:string):Record<string,unknown>=>parseSchemaRecord(v,Object.keys(v!==null&&typeof v==="object"?v:{}),at);
const femFem2dSnapshotGuardArray=(v:unknown,at:string,b:{minItems?:number;maxItems?:number}={}):unknown[]=>{if(!Array.isArray(v)||b.minItems!==undefined&&v.length<b.minItems||b.maxItems!==undefined&&v.length>b.maxItems)throw Error(`${at}: array width differs`);return v};
const femFem2dSnapshotGuardString=(v:unknown,at:string):string=>{if(typeof v!=="string")throw Error(`${at}: text required`);return v};
const femFem2dSnapshotGuardBoolean=(v:unknown,at:string):boolean=>{if(typeof v!=="boolean")throw Error(`${at}: boolean required`);return v};
const femFem2dSnapshotGuardMember=<T extends string>(v:unknown,at:string,m:readonly T[]):T=>{if(typeof v!=="string"||!m.includes(v as T))throw Error(`${at}: variant differs`);return v as T};
const femFem2dSnapshotGuardWord=(v:unknown,_at:string):Binary64=>parseBinary64(v);

function parseFemPoint(value: unknown, at: string): [Binary64, Binary64] {
  const point = femFem2dSnapshotGuardArray(value, at, { minItems: 2, maxItems: 2 });
  return [femFem2dSnapshotGuardWord(point[0], `${at}[0]`), femFem2dSnapshotGuardWord(point[1], `${at}[1]`)];
}

export function parseFemElement(value: unknown, at = "$"): FemElement {
  const kind = femFem2dSnapshotGuardMember(femFem2dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, ["bar", "beam"] as const);
  const row = parseSchemaRecord(value, ["kind", "id", "start", "end", "materialId", "sectionId"], at);
  const base = {
    id: femFem2dSnapshotGuardString(row.id, `${at}.id`),
    start: femFem2dSnapshotGuardString(row.start, `${at}.start`),
    end: femFem2dSnapshotGuardString(row.end, `${at}.end`),
    materialId: femFem2dSnapshotGuardString(row.materialId, `${at}.materialId`),
    sectionId: femFem2dSnapshotGuardString(row.sectionId, `${at}.sectionId`),
  };
  return { ...base, kind };
}

export function parseFemLoad(value: unknown, at = "$"): FemLoad {
  const kind = femFem2dSnapshotGuardMember(femFem2dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, ["nodal", "memberUdl", "area", "edge", "point", "thermal", "memberThermal", "prescribed"] as const);
  const fields: Record<FemLoad["kind"], readonly string[]> = { nodal: ["nodeId", "dof", "value"], memberUdl: ["elementId", "wx", "wy"], area: ["regionId", "pressure"], edge: ["regionId", "edge", "fx0", "fy0", "fx1", "fy1"], point: ["regionId", "x", "y", "fx", "fy"], thermal: ["regionId", "deltaT"], memberThermal: ["elementId", "deltaT"], prescribed: ["nodeId", "dof", "value"] };
  const row = parseSchemaRecord(value, ["kind", "id", ...fields[kind]], at);
  const id = femFem2dSnapshotGuardString(row.id, `${at}.id`);
  if (kind === "nodal") return { kind, id, nodeId: femFem2dSnapshotGuardString(row.nodeId, `${at}.nodeId`), dof: femFem2dSnapshotGuardMember(row.dof, `${at}.dof`, ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"] as const), value: femFem2dSnapshotGuardWord(row.value, `${at}.value`) };
  if (kind === "memberUdl") return { kind, id, elementId: femFem2dSnapshotGuardString(row.elementId, `${at}.elementId`), wx: femFem2dSnapshotGuardWord(row.wx, `${at}.wx`), wy: femFem2dSnapshotGuardWord(row.wy, `${at}.wy`) };
  if (kind === "area") return { kind, id, regionId: femFem2dSnapshotGuardString(row.regionId, `${at}.regionId`), pressure: femFem2dSnapshotGuardWord(row.pressure, `${at}.pressure`) };
  if (kind === "edge") return { kind, id, regionId: femFem2dSnapshotGuardString(row.regionId, `${at}.regionId`), edge: parseFemCount(row.edge, `${at}.edge`), fx0: femFem2dSnapshotGuardWord(row.fx0, `${at}.fx0`), fy0: femFem2dSnapshotGuardWord(row.fy0, `${at}.fy0`), fx1: femFem2dSnapshotGuardWord(row.fx1, `${at}.fx1`), fy1: femFem2dSnapshotGuardWord(row.fy1, `${at}.fy1`) };
  if (kind === "point") return { kind, id, regionId: femFem2dSnapshotGuardString(row.regionId, `${at}.regionId`), x: femFem2dSnapshotGuardWord(row.x, `${at}.x`), y: femFem2dSnapshotGuardWord(row.y, `${at}.y`), fx: femFem2dSnapshotGuardWord(row.fx, `${at}.fx`), fy: femFem2dSnapshotGuardWord(row.fy, `${at}.fy`) };
  if (kind === "thermal") return { kind, id, regionId: femFem2dSnapshotGuardString(row.regionId, `${at}.regionId`), deltaT: femFem2dSnapshotGuardWord(row.deltaT, `${at}.deltaT`) };
  if (kind === "memberThermal") return { kind, id, elementId: femFem2dSnapshotGuardString(row.elementId, `${at}.elementId`), deltaT: femFem2dSnapshotGuardWord(row.deltaT, `${at}.deltaT`) };
  return { kind, id, nodeId: femFem2dSnapshotGuardString(row.nodeId, `${at}.nodeId`), dof: femFem2dSnapshotGuardMember(row.dof, `${at}.dof`, ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"] as const), value: femFem2dSnapshotGuardWord(row.value, `${at}.value`) };
}

export function parseFemLoadCase(value: unknown, at = "$"): FemLoadCase {
  const row = parseSchemaRecord(value, ["id", "name", "loads", "selfWeight"], at);
  return {
    id: femFem2dSnapshotGuardString(row.id, `${at}.id`),
    name: femFem2dSnapshotGuardString(row.name, `${at}.name`),
    loads: femFem2dSnapshotGuardArray(row.loads, `${at}.loads`).map((load, index) => parseFemLoad(load, `${at}.loads[${index}]`)),
    selfWeight: femFem2dSnapshotGuardBoolean(row.selfWeight, `${at}.selfWeight`),
  };
}

export function parseFemCombination(value: unknown, at = "$"): FemCombination {
  const row = parseSchemaRecord(value, ["id", "name", "terms"], at);
  return {
    id: femFem2dSnapshotGuardString(row.id, `${at}.id`),
    name: femFem2dSnapshotGuardString(row.name, `${at}.name`),
    terms: femFem2dSnapshotGuardArray(row.terms, `${at}.terms`).map((value, index) => {
      const termAt = `${at}.terms[${index}]`;
      const term = parseSchemaRecord(value, ["caseId", "factor"], termAt);
      return { caseId: femFem2dSnapshotGuardString(term.caseId, `${termAt}.caseId`), factor: femFem2dSnapshotGuardWord(term.factor, `${termAt}.factor`) };
    }),
  };
}

export function parseFem2dSnapshot(value: unknown, at = "$"): Fem2dSnapshot {
  const row = parseSchemaRecord(value, ["nodes", "elements", "materials", "sections", "supports", "loadCases", "combinations", "regions", "analysis", ...(femFem2dSnapshotGuardObject(value, at)["mesh"] === undefined ? [] : ["mesh"])], at);
  const snapshot = {
    nodes: femFem2dSnapshotGuardArray(row["nodes"], `${at}.nodes`).map((item, index) => parseFemNode(item, `${at}.nodes[${index}]`)),
    elements: femFem2dSnapshotGuardArray(row["elements"], `${at}.elements`).map((item, index) => parseFemElement(item, `${at}.elements[${index}]`)),
    regions: femFem2dSnapshotGuardArray(row["regions"], `${at}.regions`).map((item, index) => parseFemRegion(item, `${at}.regions[${index}]`)),
    materials: femFem2dSnapshotGuardArray(row["materials"], `${at}.materials`).map((item, index) => parseFemMaterial(item, `${at}.materials[${index}]`)),
    sections: femFem2dSnapshotGuardArray(row["sections"], `${at}.sections`).map((item, index) => parseFemSection(item, `${at}.sections[${index}]`)),
    supports: femFem2dSnapshotGuardArray(row["supports"], `${at}.supports`).map((item, index) => parseFemSupport(item, `${at}.supports[${index}]`)),
    loadCases: femFem2dSnapshotGuardArray(row["loadCases"], `${at}.loadCases`).map((item, index) => parseFemLoadCase(item, `${at}.loadCases[${index}]`)),
    combinations: femFem2dSnapshotGuardArray(row["combinations"], `${at}.combinations`).map((item, index) => parseFemCombination(item, `${at}.combinations[${index}]`)),
    analysis: parseFemAnalysisSettings(row["analysis"], `${at}.analysis`),
    ...(row["mesh"] === undefined ? {} : { mesh: parseFemMeshSettings(row["mesh"], `${at}.mesh`) }),
  };
  const seen = new Set<string>();
  const admit = (segments: readonly string[]) => {
    const identity = encodeScopedIdentity(segments);
    if (seen.has(identity)) throw Error(`${at}: repeated entity identity`);
    seen.add(identity);
  };
  for (const [kind, rows] of [["node", snapshot.nodes], ["element", snapshot.elements], ["region", snapshot.regions], ["material", snapshot.materials], ["section", snapshot.sections], ["support", snapshot.supports], ["loadCase", snapshot.loadCases], ["combination", snapshot.combinations]] as const) {
    for (const row of rows) admit([kind, row.id]);
  }
  for (const loadCase of snapshot.loadCases) for (const load of loadCase.loads) admit(["load", loadCase.id, load.id]);
  return snapshot;
}


const femWord=(row:Record<string,unknown>,key:string,at:string,fallback:number):Binary64=>row[key]===undefined?parseBinary64(fallback):femFem2dSnapshotGuardWord(row[key],`${at}.${key}`);
const femCount=(row:Record<string,unknown>,key:string,at:string,fallback:bigint):bigint=>row[key]===undefined?fallback:parseFemCount(row[key],`${at}.${key}`);
const femFlag=(row:Record<string,unknown>,key:string,at:string,fallback:boolean):boolean=>row[key]===undefined?fallback:femFem2dSnapshotGuardBoolean(row[key],`${at}.${key}`);
const femKey=<T extends string>(row:Record<string,unknown>,key:string,at:string,keys:readonly T[],fallback:T):T=>row[key]===undefined?fallback:femFem2dSnapshotGuardMember(row[key],`${at}.${key}`,keys);

export function parseFemMeshTarget(value: unknown, at = "$"): FemMeshTarget {
  const kind = femFem2dSnapshotGuardMember(femFem2dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, ["node", "element", "region", "point"] as const);
  if (kind !== "point") return { kind, id: femFem2dSnapshotGuardString(parseSchemaRecord(value, ["kind", "id"], at).id, `${at}.id`) };
  const point = femFem2dSnapshotGuardArray(parseSchemaRecord(value, ["kind", "at"], at).at, `${at}.at`, { minItems: 2, maxItems: 2 });
  return { kind, at: [femFem2dSnapshotGuardWord(point[0], `${at}.at[0]`), femFem2dSnapshotGuardWord(point[1], `${at}.at[1]`)] };
}

export function parseFemMeshSize(value: unknown, at = "$"): FemMeshSize {
  const keys = ["id", "target", "size", ...(femFem2dSnapshotGuardObject(value, at)["radius"] === undefined ? [] : ["radius"])];
  const row = parseSchemaRecord(value, keys, at);
  return { id: femFem2dSnapshotGuardString(row.id, `${at}.id`), target: parseFemMeshTarget(row.target, `${at}.target`), size: femFem2dSnapshotGuardWord(row.size, `${at}.size`), ...(row.radius === undefined ? {} : { radius: femFem2dSnapshotGuardWord(row.radius, `${at}.radius`) }) };
}

export function parseFemMeshSettings(value: unknown, at = "$"): FemMeshSettings {
  const row = parseSchemaRecord(value, Object.keys(femFem2dSnapshotGuardObject(value, at)), at);
  const singularities = femFem2dSnapshotGuardObject(row.singularities ?? {}, `${at}.singularities`);
  const adaptive = femFem2dSnapshotGuardObject(row.adaptive ?? {}, `${at}.adaptive`);
  return {
    order: femKey(row, "order", at, ["linear", "quadratic"] as const, "linear"),
    ...(row.size === undefined ? {} : { size: femFem2dSnapshotGuardWord(row.size, `${at}.size`) }),
    minSize: femWord(row, "minSize", at, 0.001),
    maxSize: femWord(row, "maxSize", at, 10),
    growthRate: femWord(row, "growthRate", at, 1.3),
    minAngle: femWord(row, "minAngle", at, 25),
    maxElements: femCount(row, "maxElements", at, 50000n),
    smoothingIterations: femCount(row, "smoothingIterations", at, 3n),
    singularities: {
      mode: femKey(singularities, "mode", at, ["off", "detect", "refine"] as const, "refine"),
      cornerAngle: femWord(singularities, "cornerAngle", at, 200),
      sizeRatio: femWord(singularities, "sizeRatio", at, 0.2),
      ...(singularities.radius === undefined ? {} : { radius: femFem2dSnapshotGuardWord(singularities.radius, `${at}.singularities.radius`) }),
      pointLoads: femFlag(singularities, "pointLoads", at, true),
      pointSupports: femFlag(singularities, "pointSupports", at, true),
    },
    adaptive: {
      enabled: femFlag(adaptive, "enabled", at, false),
      targetError: femWord(adaptive, "targetError", at, 5),
      maxIterations: femCount(adaptive, "maxIterations", at, 3n),
      singularReach: femWord(adaptive, "singularReach", at, 2),
      passGrowth: femWord(adaptive, "passGrowth", at, 4),
    },
    sizes: femFem2dSnapshotGuardArray(row.sizes ?? [], `${at}.sizes`).map((size, index) => parseFemMeshSize(size, `${at}.sizes[${index}]`)),
  };
}

export function parseFemAnalysisSettings(value: unknown, at = "$"): FemAnalysisSettings {
  const optional = ["solver", "tolerance", "maxIterations", "preconditioner", "residualLimit", "eigenTolerance", "eigenMaxIterations", "formulation"].filter((key) => femFem2dSnapshotGuardObject(value, at)[key] !== undefined);
  const row = parseSchemaRecord(value, ["modalCount", "bucklingCount", "deformationScale", ...optional], at);
  return {
    modalCount: parseFemCount(row["modalCount"], `${at}.modalCount`),
    bucklingCount: parseFemCount(row["bucklingCount"], `${at}.bucklingCount`),
    deformationScale: femFem2dSnapshotGuardWord(row["deformationScale"], `${at}.deformationScale`),
    ...(row.solver === undefined ? {} : { solver: femFem2dSnapshotGuardMember(row.solver, `${at}.solver`, ["direct", "iterative"] as const) }),
    ...(row.preconditioner === undefined ? {} : { preconditioner: femFem2dSnapshotGuardMember(row.preconditioner, `${at}.preconditioner`, ["jacobi", "ssor"] as const) }),
    ...(row.formulation === undefined ? {} : { formulation: femFem2dSnapshotGuardMember(row.formulation, `${at}.formulation`, ["planeStress", "planeStrain"] as const) }),
    ...Object.fromEntries(["tolerance", "residualLimit", "eigenTolerance"].filter((key) => row[key] !== undefined).map((key) => [key, femFem2dSnapshotGuardWord(row[key], `${at}.${key}`)])),
    ...Object.fromEntries(["maxIterations", "eigenMaxIterations", "formulation"].filter((key) => row[key] !== undefined).map((key) => [key, parseFemCount(row[key], `${at}.${key}`)])),
  };
}

export function parseFemNode(value: unknown, at = "$"): FemNode {
  const row = parseSchemaRecord(value, ["id", "x", "y"], at);
  return {
    id: femFem2dSnapshotGuardString(row["id"], `${at}.id`),
    x: femFem2dSnapshotGuardWord(row["x"], `${at}.x`),
    y: femFem2dSnapshotGuardWord(row["y"], `${at}.y`),
  };
}

export function parseFemRegion(value: unknown, at = "$"): FemRegion {
  const row = parseSchemaRecord(value, ["id", "name", "outline", "holes", "thickness", "materialId", "meshSize"], at);
  return {
    id: femFem2dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem2dSnapshotGuardString(row["name"], `${at}.name`),
    outline: femFem2dSnapshotGuardArray(row.outline, `${at}.outline`).map((point, index) => parseFemPoint(point, `${at}.outline[${index}]`)),
    holes: femFem2dSnapshotGuardArray(row.holes, `${at}.holes`).map((hole, index) => femFem2dSnapshotGuardArray(hole, `${at}.holes[${index}]`).map((point, pointIndex) => parseFemPoint(point, `${at}.holes[${index}][${pointIndex}]`))),
    thickness: femFem2dSnapshotGuardWord(row["thickness"], `${at}.thickness`),
    materialId: femFem2dSnapshotGuardString(row["materialId"], `${at}.materialId`),
    meshSize: femFem2dSnapshotGuardWord(row["meshSize"], `${at}.meshSize`),
  };
}

export function parseFemMaterial(value: unknown, at = "$"): FemMaterial {
  const alpha = femFem2dSnapshotGuardObject(value, at)["alpha"];
  const row = parseSchemaRecord(value, ["id", "name", "e", "nu", "rho", ...(alpha === undefined ? [] : ["alpha"])], at);
  return {
    ...(alpha === undefined ? {} : { alpha: femFem2dSnapshotGuardWord(alpha, `${at}.alpha`) }),
    id: femFem2dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem2dSnapshotGuardString(row["name"], `${at}.name`),
    e: femFem2dSnapshotGuardWord(row["e"], `${at}.e`),
    nu: femFem2dSnapshotGuardWord(row["nu"], `${at}.nu`),
    rho: femFem2dSnapshotGuardWord(row["rho"], `${at}.rho`),
  };
}

export function parseFemSection(value: unknown, at = "$"): FemSection {
  const row = parseSchemaRecord(value, ["id", "name", "area", "iy"], at);
  return {
    id: femFem2dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem2dSnapshotGuardString(row["name"], `${at}.name`),
    area: femFem2dSnapshotGuardWord(row["area"], `${at}.area`),
    iy: femFem2dSnapshotGuardWord(row["iy"], `${at}.iy`),
  };
}

export function parseFemSupport(value: unknown, at = "$"): FemSupport {
  const source = femFem2dSnapshotGuardObject(value, at);
  const row = parseSchemaRecord(value, ["id", "nodeId", "fixed", ...["spring", "edge"].filter((key) => source[key] !== undefined)], at);
  return {
    ...(row["spring"] === undefined ? {} : { spring: parseFemSupportSpring(row["spring"], `${at}.spring`) }),
    ...(row["edge"] === undefined ? {} : { edge: parseFemSupportEdge(row["edge"], `${at}.edge`) }),
    id: femFem2dSnapshotGuardString(row["id"], `${at}.id`),
    nodeId: femFem2dSnapshotGuardString(row["nodeId"], `${at}.nodeId`),
    fixed: parseFemFixedDofs(row["fixed"], `${at}.fixed`),
  };
}

export function parseFemSupportSpring(value: unknown, at = "$"): FemSupportSpring {
  const row = parseSchemaRecord(value, ["tx", "ty", "rz"], at);
  return { tx: femFem2dSnapshotGuardWord(row["tx"], `${at}.tx`), ty: femFem2dSnapshotGuardWord(row["ty"], `${at}.ty`), rz: femFem2dSnapshotGuardWord(row["rz"], `${at}.rz`) };
}

export function parseFemSupportEdge(value: unknown, at = "$"): FemSupportEdge {
  const row = parseSchemaRecord(value, ["regionId", "index", "endNodeId"], at);
  return { regionId: femFem2dSnapshotGuardString(row["regionId"], `${at}.regionId`), index: parseFemCount(row["index"], `${at}.index`), endNodeId: femFem2dSnapshotGuardString(row["endNodeId"], `${at}.endNodeId`) };
}

/** 🔒️ Admits a canonical unique subsequence of the authoritative DOF order. */
export function parseFemFixedDofs(value: unknown, at = "$"): FemDof[] {
  const order = ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"] as const;
  const dofs = femFem2dSnapshotGuardArray(value, at).map((value, index) => femFem2dSnapshotGuardMember(value, `${at}[${index}]`, order));
  if (dofs.some((dof, index) => index > 0 && order.indexOf(dofs[index - 1]!) >= order.indexOf(dof))) throw Error(`${at}: canonical unique DOF set required`);
  return dofs;
}
