import {encodeScopedIdentity} from "@semio-tech/framework/replication";
import {parseSchemaRecord} from "@semio-tech/framework/schema/record";
import {type Binary64,parseBinary64} from "@semio-tech/framework/value/ieee754";
/** 🧬️ Fem3d snapshot schema — artifact-lane fields only. */

//#region 🔖️Entities
/** 📍️ A structural node: a stable id and a global position, plain SI meters. Mirrors Rust `FemNode`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export interface FemNode {
  id: string;
  x: Binary64;
  y: Binary64;
  z: Binary64;
}

/** 🔒️ A DOF tag mirroring the FEM 3D degrees of freedom. Mirrors Rust `FemDof`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`, re-exported from `fem2d::FemDof`). */
export type FemDof = "Tx" | "Ty" | "Tz" | "Rx" | "Ry" | "Rz";

/** 🧭️ The world axis a solid's footprint is extruded along. Mirrors Rust `FemAxis`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export type FemAxis = "x" | "y" | "z";

/** 🔩️ A two-node member: an axial `Bar` or a full 6-DOF `Frame` with a local-axis `roll` angle
 * (radians). Mirrors Rust `FemElement` (`🗿️artifacts/🧊️3d/🦀️.rs`), tagged on `kind`. */
export type FemElement =
  | { kind: "bar"; id: string; start: string; end: string; materialId: string; sectionId: string }
  | { kind: "frame"; id: string; start: string; end: string; materialId: string; sectionId: string; roll: Binary64 };

/** 🧱️ Linear-elastic isotropic material: Young's modulus `e`, shear modulus `g` (Pa), Poisson's ratio
 * `nu` (dimensionless), density `rho` (kg/m3). Mirrors Rust `FemMaterial`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export interface FemMaterial {
  id: string;
  name: string;
  e: Binary64;
  g: Binary64;
  nu: Binary64;
  rho: Binary64;
  alpha?: Binary64;
}

/** 📐️ Cross-section properties: area (m2), second moments of area about local y/z (m4), torsion
 * constant (m4). Mirrors Rust `FemSection` (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export interface FemSection {
  id: string;
  name: string;
  area: Binary64;
  iy: Binary64;
  iz: Binary64;
  j: Binary64;
}

/** 🌀️ Spring stiffnesses of a support: N/m and N·m/rad at a node, per square metre on a face. */
export interface FemSupportSpring {
  tx: Binary64;
  ty: Binary64;
  tz: Binary64;
  rx: Binary64;
  ry: Binary64;
  rz: Binary64;
}

/** 🔲️ A face of a solid: 0 the base, 1 the top, 2 + i the side wall over footprint edge i. */
export interface FemSupportFace {
  solidId: string;
  index: bigint;
}

/** 🛡️ A support of one node or of one solid face: restrained DOFs and elastic ones. Mirrors Rust `FemSupport`. */
export interface FemSupport {
  id: string;
  nodeId: string;
  fixed: FemDof[];
  spring?: FemSupportSpring;
  face?: FemSupportFace;
}

/** 🧱️ A meshed continuum solid — a polygon footprint (with optional holes) extruded upward from
 * `baseZ` by `height` across `layers` equal-height layers. Mirrors Rust `FemSolid`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export interface FemSolid {
  id: string;
  name: string;
  outline: [Binary64, Binary64][];
  holes: [Binary64, Binary64][][];
  baseZ: Binary64;
  height: Binary64;
  layers: bigint;
  meshSize: Binary64;
  materialId: string;
  axis: FemAxis;
}

/** 🏋️ A load — a nodal force/moment, a member UDL, a pressure over a solid's top, a face traction, a point force inside a solid,
 * a temperature change of a solid or member, or a prescribed displacement. Mirrors Rust `FemLoad`, tagged on `kind`. */
export type FemLoad =
  | { kind: "nodal"; id: string; nodeId: string; dof: FemDof; value: Binary64 }
  | { kind: "memberUdl"; id: string; elementId: string; wx: Binary64; wy: Binary64; wz: Binary64 }
  | { kind: "area"; id: string; solidId: string; pressure: Binary64 }
  | { kind: "face"; id: string; solidId: string; face: bigint; fx: Binary64; fy: Binary64; fz: Binary64 }
  | { kind: "point"; id: string; solidId: string; x: Binary64; y: Binary64; z: Binary64; fx: Binary64; fy: Binary64; fz: Binary64 }
  | { kind: "thermal"; id: string; solidId: string; deltaT: Binary64 }
  | { kind: "memberThermal"; id: string; elementId: string; deltaT: Binary64 }
  | { kind: "prescribed"; id: string; nodeId: string; dof: FemDof; value: Binary64 };

/** 📦️ A named set of loads applied together for one analysis run, optionally including self-weight.
 * Mirrors Rust `FemLoadCase` (`🗿️artifacts/🧊️3d/🦀️.rs`). */
export interface FemLoadCase {
  id: string;
  name: string;
  loads: FemLoad[];
  selfWeight: boolean;
}

/** 📦️ A linear combination of load cases — case id → factor terms superposed from already-solved
 * case results. Mirrors Rust `FemCombination` (`🗿️artifacts/🧊️3d/🦀️.rs`, `BTreeMap<String, f64>`). */
export interface FemCombination {
  id: string;
  name: string;
  terms: Map<string, Binary64>;
}

/** ⚙️ Analysis settings: mode/factor counts for modal and buckling analyses, plus a deformation
 * display scale for the UI layer. Mirrors Rust `FemAnalysisSettings`
 * (`🗿️artifacts/🧊️3d/🦀️.rs`, re-exported from `fem2d::FemAnalysisSettings`). */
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
}

/** 🔺️ Element order of the mesh. Mirrors Rust `FemElementOrder`. */
export type FemElementOrder = "linear" | "quadratic";
/** 🚨️ Singularity handling of the mesher. Mirrors Rust `FemSingularityMode`. */
export type FemSingularityMode = "off" | "detect" | "refine";
export type FemSolver = "direct" | "iterative";
export type FemPreconditioner = "jacobi" | "ssor";
export interface FemSingularitySettings { mode: FemSingularityMode; cornerAngle: Binary64; sizeRatio: Binary64; radius?: Binary64; pointLoads: boolean; pointSupports: boolean }
export interface FemAdaptiveSettings { enabled: boolean; targetError: Binary64; maxIterations: bigint; singularReach: Binary64; passGrowth: Binary64 }
/** 🎯️ Where a local mesh size applies. Mirrors Rust `FemMeshTarget`, tagged on `kind`. */
export type FemMeshTarget =
  | { kind: "node"; id: string }
  | { kind: "element"; id: string }
  | { kind: "solid"; id: string }
  | { kind: "point"; at: [Binary64, Binary64, Binary64] };
export interface FemMeshSize { id: string; target: FemMeshTarget; size: Binary64; radius?: Binary64 }
/** 🕸️ Meshing controls. Mirrors Rust `FemMeshSettings`. */
export interface FemMeshSettings { order: FemElementOrder; size?: Binary64; minSize: Binary64; maxSize: Binary64; growthRate: Binary64; minAngle: Binary64; maxElements: bigint; smoothingIterations: bigint; singularities: FemSingularitySettings; adaptive: FemAdaptiveSettings; sizes: FemMeshSize[] }
//#endregion 🔖️Entities

export interface Fem3dSnapshot {
  /** 🔘️ @state artifact */
  nodes: FemNode[];
  /** 🧮️ @state artifact */
  elements: FemElement[];
  /** 🪵️ @state artifact */
  materials: FemMaterial[];
  /** ✂️ @state artifact */
  sections: FemSection[];
  /** 🧊️ @state artifact */
  solids: FemSolid[];
  /** 🏗️ @state artifact */
  supports: FemSupport[];
  /** ⚖️ @state artifact */
  loadCases: FemLoadCase[];
  /** 🗃️ @state artifact */
  combinations: FemCombination[];
  /** 🔭️ @state artifact */
  analysis: FemAnalysisSettings;
  /** 🕸️ @state artifact */
  mesh?: FemMeshSettings;
}

/** 🛂️ Admit every unsigned native count without floating-point coercion. */
export function parseFemCount(value:unknown,at="$"):bigint{if(typeof value!=="bigint"||value<0n||value>18446744073709551615n)throw Error(`${at}: unsigned64 count required`);return value}
const femFem3dSnapshotGuardObject=(v:unknown,at:string):Record<string,unknown>=>parseSchemaRecord(v,Object.keys(v!==null&&typeof v==="object"?v:{}),at);
const femFem3dSnapshotGuardArray=(v:unknown,at:string,b:{minItems?:number;maxItems?:number}={}):unknown[]=>{if(!Array.isArray(v)||b.minItems!==undefined&&v.length<b.minItems||b.maxItems!==undefined&&v.length>b.maxItems)throw Error(`${at}: array width differs`);return v};
const femFem3dSnapshotGuardString=(v:unknown,at:string):string=>{if(typeof v!=="string")throw Error(`${at}: text required`);return v};
const femFem3dSnapshotGuardBoolean=(v:unknown,at:string):boolean=>{if(typeof v!=="boolean")throw Error(`${at}: boolean required`);return v};
const femFem3dSnapshotGuardMember=<T extends string>(v:unknown,at:string,m:readonly T[]):T=>{if(typeof v!=="string"||!m.includes(v as T))throw Error(`${at}: variant differs`);return v as T};
const femFem3dSnapshotGuardWord=(v:unknown,_at:string):Binary64=>parseBinary64(v);
function parseFemTerms(value:unknown,at:string):Map<string,Binary64>{if(!(value instanceof Map))throw Error(`${at}: owned map required`);const out=new Map<string,Binary64>();for(const[key,v]of value){if(typeof key!=="string")throw Error(`${at}: text map key required`);out.set(key,femFem3dSnapshotGuardWord(v,`${at}.${key}`))}return out}

function parseFemPoint(value: unknown, at: string): [Binary64, Binary64] {
  const point = femFem3dSnapshotGuardArray(value, at, { minItems: 2, maxItems: 2 });
  return [femFem3dSnapshotGuardWord(point[0], `${at}[0]`), femFem3dSnapshotGuardWord(point[1], `${at}[1]`)];
}

export function parseFemElement(value: unknown, at = "$"): FemElement {
  const kind = femFem3dSnapshotGuardMember(femFem3dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, ["bar", "frame"] as const);
  const row = parseSchemaRecord(value, ["kind", "id", "start", "end", "materialId", "sectionId", ...(kind === "frame" ? ["roll"] : [])], at);
  const base = {
    id: femFem3dSnapshotGuardString(row.id, `${at}.id`),
    start: femFem3dSnapshotGuardString(row.start, `${at}.start`),
    end: femFem3dSnapshotGuardString(row.end, `${at}.end`),
    materialId: femFem3dSnapshotGuardString(row.materialId, `${at}.materialId`),
    sectionId: femFem3dSnapshotGuardString(row.sectionId, `${at}.sectionId`),
  };
  return kind === "frame" ? { ...base, kind, roll: femFem3dSnapshotGuardWord(row.roll, `${at}.roll`) } : { ...base, kind };
}

const FEM_LOAD_FIELDS = {
  nodal: ["nodeId", "dof", "value"],
  memberUdl: ["elementId", "wx", "wy", "wz"],
  area: ["solidId", "pressure"],
  face: ["solidId", "face", "fx", "fy", "fz"],
  point: ["solidId", "x", "y", "z", "fx", "fy", "fz"],
  thermal: ["solidId", "deltaT"],
  memberThermal: ["elementId", "deltaT"],
  prescribed: ["nodeId", "dof", "value"],
} as const;

export function parseFemLoad(value: unknown, at = "$"): FemLoad {
  const kind = femFem3dSnapshotGuardMember(femFem3dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, Object.keys(FEM_LOAD_FIELDS) as (keyof typeof FEM_LOAD_FIELDS)[]);
  const row = parseSchemaRecord(value, ["kind", "id", ...FEM_LOAD_FIELDS[kind]], at);
  const load: Record<string, unknown> = { kind, id: femFem3dSnapshotGuardString(row.id, `${at}.id`) };
  for (const key of FEM_LOAD_FIELDS[kind]) {
    if (key === "nodeId" || key === "elementId" || key === "solidId") load[key] = femFem3dSnapshotGuardString(row[key], `${at}.${key}`);
    else if (key === "dof") load[key] = femFem3dSnapshotGuardMember(row[key], `${at}.${key}`, ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"] as const);
    else if (key === "face") load[key] = parseFemCount(row[key], `${at}.${key}`);
    else load[key] = femFem3dSnapshotGuardWord(row[key], `${at}.${key}`);
  }
  return load as unknown as FemLoad;
}

export function parseFemLoadCase(value: unknown, at = "$"): FemLoadCase {
  const row = parseSchemaRecord(value, ["id", "name", "loads", "selfWeight"], at);
  return {
    id: femFem3dSnapshotGuardString(row.id, `${at}.id`),
    name: femFem3dSnapshotGuardString(row.name, `${at}.name`),
    loads: femFem3dSnapshotGuardArray(row.loads, `${at}.loads`).map((load, index) => parseFemLoad(load, `${at}.loads[${index}]`)),
    selfWeight: femFem3dSnapshotGuardBoolean(row.selfWeight, `${at}.selfWeight`),
  };
}

export function parseFem3dSnapshot(value: unknown, at = "$"): Fem3dSnapshot {
  const row = parseSchemaRecord(value, ["nodes", "elements", "materials", "sections", "supports", "loadCases", "combinations", "solids", "analysis", ...(femFem3dSnapshotGuardObject(value, at)["mesh"] === undefined ? [] : ["mesh"])], at);
  const snapshot = {
    nodes: femFem3dSnapshotGuardArray(row["nodes"], `${at}.nodes`).map((item, index) => parseFemNode(item, `${at}.nodes[${index}]`)),
    elements: femFem3dSnapshotGuardArray(row["elements"], `${at}.elements`).map((item, index) => parseFemElement(item, `${at}.elements[${index}]`)),
    materials: femFem3dSnapshotGuardArray(row["materials"], `${at}.materials`).map((item, index) => parseFemMaterial(item, `${at}.materials[${index}]`)),
    sections: femFem3dSnapshotGuardArray(row["sections"], `${at}.sections`).map((item, index) => parseFemSection(item, `${at}.sections[${index}]`)),
    solids: femFem3dSnapshotGuardArray(row["solids"], `${at}.solids`).map((item, index) => parseFemSolid(item, `${at}.solids[${index}]`)),
    supports: femFem3dSnapshotGuardArray(row["supports"], `${at}.supports`).map((item, index) => parseFemSupport(item, `${at}.supports[${index}]`)),
    loadCases: femFem3dSnapshotGuardArray(row["loadCases"], `${at}.loadCases`).map((item, index) => parseFemLoadCase(item, `${at}.loadCases[${index}]`)),
    combinations: femFem3dSnapshotGuardArray(row["combinations"], `${at}.combinations`).map((item, index) => parseFemCombination(item, `${at}.combinations[${index}]`)),
    analysis: parseFemAnalysisSettings(row["analysis"], `${at}.analysis`),
    ...(row["mesh"] === undefined ? {} : { mesh: parseFemMeshSettings(row["mesh"], `${at}.mesh`) }),
  };
  const seen = new Set<string>();
  const admit = (segments: readonly string[]) => {
    const identity = encodeScopedIdentity(segments);
    if (seen.has(identity)) throw Error(`${at}: repeated entity identity`);
    seen.add(identity);
  };
  for (const [kind, rows] of [["node", snapshot.nodes], ["element", snapshot.elements], ["solid", snapshot.solids], ["material", snapshot.materials], ["section", snapshot.sections], ["support", snapshot.supports], ["loadCase", snapshot.loadCases], ["combination", snapshot.combinations]] as const) {
    for (const row of rows) admit([kind, row.id]);
  }
  for (const loadCase of snapshot.loadCases) for (const load of loadCase.loads) admit(["load", loadCase.id, load.id]);
  return snapshot;
}


const femWord=(row:Record<string,unknown>,key:string,at:string,fallback:number):Binary64=>row[key]===undefined?parseBinary64(fallback):femFem3dSnapshotGuardWord(row[key],`${at}.${key}`);
const femCount=(row:Record<string,unknown>,key:string,at:string,fallback:bigint):bigint=>row[key]===undefined?fallback:parseFemCount(row[key],`${at}.${key}`);
const femFlag=(row:Record<string,unknown>,key:string,at:string,fallback:boolean):boolean=>row[key]===undefined?fallback:femFem3dSnapshotGuardBoolean(row[key],`${at}.${key}`);
const femKey=<T extends string>(row:Record<string,unknown>,key:string,at:string,keys:readonly T[],fallback:T):T=>row[key]===undefined?fallback:femFem3dSnapshotGuardMember(row[key],`${at}.${key}`,keys);

export function parseFemMeshTarget(value: unknown, at = "$"): FemMeshTarget {
  const kind = femFem3dSnapshotGuardMember(femFem3dSnapshotGuardObject(value, at)["kind"], `${at}.kind`, ["node", "element", "solid", "point"] as const);
  if (kind !== "point") return { kind, id: femFem3dSnapshotGuardString(parseSchemaRecord(value, ["kind", "id"], at).id, `${at}.id`) };
  const point = femFem3dSnapshotGuardArray(parseSchemaRecord(value, ["kind", "at"], at).at, `${at}.at`, { minItems: 3, maxItems: 3 });
  return { kind, at: [femFem3dSnapshotGuardWord(point[0], `${at}.at[0]`), femFem3dSnapshotGuardWord(point[1], `${at}.at[1]`), femFem3dSnapshotGuardWord(point[2], `${at}.at[2]`)] };
}

export function parseFemMeshSize(value: unknown, at = "$"): FemMeshSize {
  const keys = ["id", "target", "size", ...(femFem3dSnapshotGuardObject(value, at)["radius"] === undefined ? [] : ["radius"])];
  const row = parseSchemaRecord(value, keys, at);
  return { id: femFem3dSnapshotGuardString(row.id, `${at}.id`), target: parseFemMeshTarget(row.target, `${at}.target`), size: femFem3dSnapshotGuardWord(row.size, `${at}.size`), ...(row.radius === undefined ? {} : { radius: femFem3dSnapshotGuardWord(row.radius, `${at}.radius`) }) };
}

export function parseFemMeshSettings(value: unknown, at = "$"): FemMeshSettings {
  const row = parseSchemaRecord(value, Object.keys(femFem3dSnapshotGuardObject(value, at)), at);
  const singularities = femFem3dSnapshotGuardObject(row.singularities ?? {}, `${at}.singularities`);
  const adaptive = femFem3dSnapshotGuardObject(row.adaptive ?? {}, `${at}.adaptive`);
  return {
    order: femKey(row, "order", at, ["linear", "quadratic"] as const, "linear"),
    ...(row.size === undefined ? {} : { size: femFem3dSnapshotGuardWord(row.size, `${at}.size`) }),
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
      ...(singularities.radius === undefined ? {} : { radius: femFem3dSnapshotGuardWord(singularities.radius, `${at}.singularities.radius`) }),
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
    sizes: femFem3dSnapshotGuardArray(row.sizes ?? [], `${at}.sizes`).map((size, index) => parseFemMeshSize(size, `${at}.sizes[${index}]`)),
  };
}

export function parseFemAnalysisSettings(value: unknown, at = "$"): FemAnalysisSettings {
  const optional = ["solver", "tolerance", "maxIterations", "preconditioner", "residualLimit", "eigenTolerance", "eigenMaxIterations"].filter((key) => femFem3dSnapshotGuardObject(value, at)[key] !== undefined);
  const row = parseSchemaRecord(value, ["modalCount", "bucklingCount", "deformationScale", ...optional], at);
  return {
    modalCount: parseFemCount(row["modalCount"], `${at}.modalCount`),
    bucklingCount: parseFemCount(row["bucklingCount"], `${at}.bucklingCount`),
    deformationScale: femFem3dSnapshotGuardWord(row["deformationScale"], `${at}.deformationScale`),
    ...(row.solver === undefined ? {} : { solver: femFem3dSnapshotGuardMember(row.solver, `${at}.solver`, ["direct", "iterative"] as const) }),
    ...(row.preconditioner === undefined ? {} : { preconditioner: femFem3dSnapshotGuardMember(row.preconditioner, `${at}.preconditioner`, ["jacobi", "ssor"] as const) }),
    ...Object.fromEntries(["tolerance", "residualLimit", "eigenTolerance"].filter((key) => row[key] !== undefined).map((key) => [key, femFem3dSnapshotGuardWord(row[key], `${at}.${key}`)])),
    ...Object.fromEntries(["maxIterations", "eigenMaxIterations"].filter((key) => row[key] !== undefined).map((key) => [key, parseFemCount(row[key], `${at}.${key}`)])),
  };
}

export function parseFemNode(value: unknown, at = "$"): FemNode {
  const row = parseSchemaRecord(value, ["id", "x", "y", "z"], at);
  return {
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    x: femFem3dSnapshotGuardWord(row["x"], `${at}.x`),
    y: femFem3dSnapshotGuardWord(row["y"], `${at}.y`),
    z: femFem3dSnapshotGuardWord(row["z"], `${at}.z`),
  };
}

export function parseFemSolid(value: unknown, at = "$"): FemSolid {
  const row = parseSchemaRecord(value, ["id", "name", "outline", "holes", "baseZ", "height", "layers", "meshSize", "materialId", "axis"], at);
  return {
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem3dSnapshotGuardString(row["name"], `${at}.name`),
    outline: femFem3dSnapshotGuardArray(row.outline, `${at}.outline`).map((point, index) => parseFemPoint(point, `${at}.outline[${index}]`)),
    holes: femFem3dSnapshotGuardArray(row.holes, `${at}.holes`).map((hole, index) => femFem3dSnapshotGuardArray(hole, `${at}.holes[${index}]`).map((point, pointIndex) => parseFemPoint(point, `${at}.holes[${index}][${pointIndex}]`))),
    baseZ: femFem3dSnapshotGuardWord(row["baseZ"], `${at}.baseZ`),
    height: femFem3dSnapshotGuardWord(row["height"], `${at}.height`),
    layers: parseFemCount(row["layers"], `${at}.layers`),
    meshSize: femFem3dSnapshotGuardWord(row["meshSize"], `${at}.meshSize`),
    materialId: femFem3dSnapshotGuardString(row["materialId"], `${at}.materialId`),
    axis: femFem3dSnapshotGuardMember(row["axis"], `${at}.axis`, ["x", "y", "z"] as const),
  };
}

export function parseFemMaterial(value: unknown, at = "$"): FemMaterial {
  const alpha = femFem3dSnapshotGuardObject(value, at)["alpha"];
  const row = parseSchemaRecord(value, ["id", "name", "e", "g", "nu", "rho", ...(alpha === undefined ? [] : ["alpha"])], at);
  return {
    ...(alpha === undefined ? {} : { alpha: femFem3dSnapshotGuardWord(alpha, `${at}.alpha`) }),
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem3dSnapshotGuardString(row["name"], `${at}.name`),
    e: femFem3dSnapshotGuardWord(row["e"], `${at}.e`),
    g: femFem3dSnapshotGuardWord(row["g"], `${at}.g`),
    nu: femFem3dSnapshotGuardWord(row["nu"], `${at}.nu`),
    rho: femFem3dSnapshotGuardWord(row["rho"], `${at}.rho`),
  };
}

export function parseFemSection(value: unknown, at = "$"): FemSection {
  const row = parseSchemaRecord(value, ["id", "name", "area", "iy", "iz", "j"], at);
  return {
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem3dSnapshotGuardString(row["name"], `${at}.name`),
    area: femFem3dSnapshotGuardWord(row["area"], `${at}.area`),
    iy: femFem3dSnapshotGuardWord(row["iy"], `${at}.iy`),
    iz: femFem3dSnapshotGuardWord(row["iz"], `${at}.iz`),
    j: femFem3dSnapshotGuardWord(row["j"], `${at}.j`),
  };
}

export function parseFemSupport(value: unknown, at = "$"): FemSupport {
  const present = femFem3dSnapshotGuardObject(value, at);
  const row = parseSchemaRecord(value, ["id", "nodeId", "fixed", ...["spring", "face"].filter((key) => Object.hasOwn(present, key))], at);
  const support: FemSupport = {
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    nodeId: femFem3dSnapshotGuardString(row["nodeId"], `${at}.nodeId`),
    fixed: parseFemFixedDofs(row["fixed"], `${at}.fixed`),
  };
  if (Object.hasOwn(row, "spring")) {
    const spring = parseSchemaRecord(row["spring"], ["tx", "ty", "tz", "rx", "ry", "rz"], `${at}.spring`);
    support.spring = Object.fromEntries(["tx", "ty", "tz", "rx", "ry", "rz"].map((key) => [key, femFem3dSnapshotGuardWord(spring[key], `${at}.spring.${key}`)])) as unknown as FemSupportSpring;
  }
  if (Object.hasOwn(row, "face")) {
    const face = parseSchemaRecord(row["face"], ["solidId", "index"], `${at}.face`);
    support.face = { solidId: femFem3dSnapshotGuardString(face["solidId"], `${at}.face.solidId`), index: parseFemCount(face["index"], `${at}.face.index`) };
  }
  return support;
}

export function parseFemCombination(value: unknown, at = "$"): FemCombination {
  const row = parseSchemaRecord(value, ["id", "name", "terms"], at);
  return {
    id: femFem3dSnapshotGuardString(row["id"], `${at}.id`),
    name: femFem3dSnapshotGuardString(row["name"], `${at}.name`),
    terms: parseFemTerms(row["terms"], `${at}.terms`),
  };
}

/** 🔒️ Admits a canonical unique subsequence of the authoritative DOF order. */
export function parseFemFixedDofs(value: unknown, at = "$"): FemDof[] {
  const order = ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"] as const;
  const dofs = femFem3dSnapshotGuardArray(value, at).map((value, index) => femFem3dSnapshotGuardMember(value, `${at}[${index}]`, order));
  if (dofs.some((dof, index) => index > 0 && order.indexOf(dofs[index - 1]!) >= order.indexOf(dof))) throw Error(`${at}: canonical unique DOF set required`);
  return dofs;
}
