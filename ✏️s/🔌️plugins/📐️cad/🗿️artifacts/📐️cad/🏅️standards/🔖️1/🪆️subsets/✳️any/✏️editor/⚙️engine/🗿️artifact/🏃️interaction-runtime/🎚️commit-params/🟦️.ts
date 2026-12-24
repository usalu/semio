/** 🎚️ The optional commit parameters of the blend, transform, feature, loft and curve commits: resolved, or refused by name with a localized reason. */
import type { Vec3 } from "@semio-tech/framework/3d";
import { finiteOrNull, vec3OrNull } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { type LocalizedLabel, localizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { BLEND_REFUSALS } from "../../../🎬️actions/🎰️interaction-state/🎨️edge-blend/🗣️refusals/🟦️.ts";

/** 🛑️ A commit whose operands are invalid or cannot be honoured, with the reason in both languages. */
export class CommitRefusal extends Error {
  readonly label: LocalizedLabel;
  constructor(en: string, de: string) {
    super(en);
    this.label = localizedLabel(en, de);
  }
}

type ParamKind = "ids" | "several" | "id" | "point" | "optionalPoint" | "unit" | "number" | "positive" | "flag" | "count" | "degree" | "points" | "sections" | "wire" | "wireList" | "network";

const COMMIT_PARAMS: Readonly<Record<string, Readonly<Record<string, ParamKind>>>> = {
  "edit.fillet": { edges: "ids", radius: "positive" },
  "edit.chamfer": { edges: "ids", distance: "positive" },
  "solid.union": { targets: "several" },
  "solid.intersection": { first: "ids", second: "ids" },
  "solid.difference": { base: "ids", cutters: "ids" },
  "edit.split": { targets: "ids", cutters: "ids" },
  "edit.trim": { targets: "ids", cutters: "ids" },
  "transform.copy": { targets: "ids", from: "point", to: "point", count: "count", spacing: "optionalPoint" },
  "transform.rotate": { targets: "ids", center: "point", angle: "number", keepOriginal: "flag" },
  "transform.mirror": { targets: "ids", start: "point", end: "point", keepOriginal: "flag" },
  "transform.scale1d": { targets: "ids", origin: "point", axis: "unit", factor: "positive" },
  "transform.scale3d": { targets: "ids", origin: "point", factor: "positive" },
  "feature.offsetFaces": { faceIds: "ids", distance: "number", bothSides: "flag" },
  "feature.extrudeWireToSolid": { wireId: "id", direction: "unit", distance: "number", bothSides: "flag" },
  "curve.controlPoint": { points: "points", degree: "degree", closed: "flag" },
  "curve.interpolate": { points: "points", closed: "flag" },
  "surface.sweep1": { rail: "wire", sections: "wireList" },
  "surface.sweep2": { railA: "wire", railB: "wire", sections: "wireList" },
  "surface.network": { curves: "network" },
  "surface.loft": { sections: "sections", closed: "flag", ruled: "flag" },
};

const idOf = (value: unknown): string | null => {
  const id = typeof value === "string" ? value : (value as { id?: unknown } | null)?.id;
  return typeof id === "string" && id.length > 0 ? id : null;
};
const whole = (value: unknown, high: number): boolean => Number.isInteger(value) && (value as number) >= 1 && (value as number) <= high;
const list = (value: unknown, least: number, item: (entry: unknown) => boolean): boolean => Array.isArray(value) && value.length >= least && value.every(item);

const record = (value: unknown): boolean => typeof value === "object" && value !== null && !Array.isArray(value) && idOf(value) !== null;

const HOLDS: Readonly<Record<ParamKind, (value: unknown) => boolean>> = {
  ids: (value) => list(value, 1, (entry) => idOf(entry) !== null),
  several: (value) => list(value, 1, (entry) => idOf(entry) !== null) && new Set((value as readonly unknown[]).map(idOf)).size >= 2,
  id: (value) => typeof value === "string" && value.length > 0,
  point: (value) => vec3OrNull(value) !== null,
  optionalPoint: (value) => vec3OrNull(value) !== null,
  unit: (value) => {
    const unit = vec3OrNull(value);
    return unit !== null && Math.abs(Math.hypot(...unit) - 1) <= 1e-6;
  },
  number: (value) => finiteOrNull(value) !== null,
  positive: (value) => (finiteOrNull(value) ?? 0) > 0,
  flag: (value) => typeof value === "boolean",
  count: (value) => whole(value, 256),
  degree: (value) => whole(value, 5),
  points: (value) => list(value, 2, (entry) => vec3OrNull(entry) !== null),
  sections: (value) => list(value, 2, record),
  wire: record,
  wireList: (value) => list(value, 1, record),
  network: (value) => list(value, 4, record),
};

const REASONS: Readonly<Record<string, readonly [string, string]>> = {
  edges: [BLEND_REFUSALS["no-edges"].en, BLEND_REFUSALS["no-edges"].de],
  radius: ["The radius must be greater than zero.", "Der Radius muss größer als null sein."],
  distance: ["The distance must be greater than zero.", "Der Abstand muss größer als null sein."],
  targets: ["Select at least one object.", "Wähle mindestens ein Objekt."],
  "solid.union targets": ["A union needs at least two solids.", "Eine Vereinigung braucht mindestens zwei Volumenkörper."],
  first: ["Select at least one object for the first set.", "Wähle mindestens ein Objekt für die erste Menge."],
  second: ["Select at least one object for the second set.", "Wähle mindestens ein Objekt für die zweite Menge."],
  base: ["Select at least one base object.", "Wähle mindestens ein Basisobjekt."],
  cutters: ["Select at least one cutter.", "Wähle mindestens ein Schneidwerkzeug."],
  faceIds: ["Select at least one face.", "Wähle mindestens eine Fläche."],
  wireId: ["Select a wire.", "Wähle einen Linienzug."],
  count: ["The number of copies must be a whole number from 1 to 256.", "Die Anzahl der Kopien muss eine ganze Zahl von 1 bis 256 sein."],
  spacing: ["The spacing of the copies must be a vector.", "Der Abstand der Kopien muss ein Vektor sein."],
  axis: ["The scale axis must be a unit vector.", "Die Skalierachse muss ein Einheitsvektor sein."],
  direction: ["The direction must be a unit vector.", "Die Richtung muss ein Einheitsvektor sein."],
  factor: ["The scale factor must be greater than zero.", "Der Skalierfaktor muss größer als null sein."],
  start: ["The mirror line needs two points apart in plan.", "Die Spiegelachse braucht zwei im Grundriss verschiedene Punkte."],
  degree: ["The degree must be a whole number from 1 to 5.", "Der Grad muss eine ganze Zahl von 1 bis 5 sein."],
  points: ["There are too few points for this curve.", "Für diese Kurve sind es zu wenige Punkte."],
  sections: ["Pick enough section curves.", "Wähle genügend Profilkurven."],
  rail: ["Pick one rail curve.", "Wähle eine Führungskurve."],
  railA: ["Pick the first rail curve.", "Wähle die erste Führungskurve."],
  railB: ["Pick the second rail curve.", "Wähle die zweite Führungskurve."],
  curves: ["A network needs at least four curves.", "Ein Netz braucht mindestens vier Kurven."],
};

/** 🎚️ True for the commits whose parameter names are fixed. */
export function hasCommitParams(action: string): boolean {
  return Object.prototype.hasOwnProperty.call(COMMIT_PARAMS, action);
}

/** 🎚️ Checks the parameters of one commit by their exact names: resolved (with the copy `offsets` and wire records as ids), or every refused name. */
export function resolveCommitParams(action: string, params: Readonly<Record<string, unknown>>): { readonly resolved: Readonly<Record<string, unknown>>; readonly refused: readonly string[] } {
  const names = COMMIT_PARAMS[action]!;
  const refused = Object.keys(params).filter((name) => !(name in names));
  for (const [name, kind] of Object.entries(names)) {
    const value = params[name];
    if (value === undefined ? kind !== "optionalPoint" : !HOLDS[kind](value)) refused.push(name);
  }
  if (action.startsWith("curve.") && refused.length === 0 && (params.points as readonly unknown[]).length < Math.max(((params.degree as number | undefined) ?? 1) + 1, params.closed ? 3 : 2)) refused.push("points");
  if (action === "transform.mirror" && !refused.includes("start") && !refused.includes("end")) {
    const [start, end] = [vec3OrNull(params.start)!, vec3OrNull(params.end)!];
    if (start[0] === end[0] && start[1] === end[1]) refused.push("start");
  }
  if (refused.length > 0) return { resolved: {}, refused };
  const resolved: Record<string, unknown> = { ...params };
  for (const [name, kind] of Object.entries(names)) {
    if (kind === "wire") resolved[name] = idOf(params[name]);
    else if (kind === "sections" || kind === "wireList" || kind === "network") resolved[name] = (params[name] as readonly unknown[]).map(idOf);
  }
  if (action === "transform.copy") {
    const [from, to] = [vec3OrNull(params.from)!, vec3OrNull(params.to)!];
    const spacing = vec3OrNull(params.spacing) ?? [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    resolved.offsets = Array.from({ length: params.count as number }, (_, i) => spacing.map((part) => part * (i + 1)));
  }
  return { resolved, refused };
}

/** 🎚️ The resolved parameters of a commit (missing and null parameters are absent), or a {@link CommitRefusal} for the first refused one. */
export function admitCommitParams(action: string, params: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const given = Object.fromEntries(Object.entries(params).filter(([name, value]) => !name.startsWith("__") && value !== null && value !== undefined));
  const { resolved, refused } = resolveCommitParams(action, given);
  if (refused.length === 0) return resolved;
  const name = refused[0]!;
  throw new CommitRefusal(...(REASONS[`${action} ${name}`] ?? REASONS[name] ?? ([`The parameter "${name}" is missing or not allowed here.`, `Der Parameter „${name}“ fehlt oder ist hier nicht erlaubt.`] as const)));
}

/** 🪞️ Where a geometric transform commit puts a point. */
export function transformPoint(action: string, params: Readonly<Record<string, unknown>>, point: Vec3): Vec3 {
  if (action === "transform.rotate" || action === "transform.mirror") {
    const [ax, ay] = (action === "transform.rotate" ? params.center : params.start) as Vec3;
    const [x, y] = [point[0] - ax, point[1] - ay];
    if (action === "transform.rotate") {
      const [cos, sin] = [Math.cos(params.angle as number), Math.sin(params.angle as number)];
      return [ax + x * cos - y * sin, ay + x * sin + y * cos, point[2]];
    }
    const end = params.end as Vec3;
    const length = Math.hypot(end[0] - ax, end[1] - ay);
    const [ux, uy] = [(end[0] - ax) / length, (end[1] - ay) / length];
    const along = x * ux + y * uy;
    return [ax + 2 * along * ux - x, ay + 2 * along * uy - y, point[2]];
  }
  const origin = params.origin as Vec3;
  const factor = params.factor as number;
  if (action === "transform.scale3d") return [origin[0] + (point[0] - origin[0]) * factor, origin[1] + (point[1] - origin[1]) * factor, origin[2] + (point[2] - origin[2]) * factor];
  const axis = params.axis as Vec3;
  const along = (point[0] - origin[0]) * axis[0] + (point[1] - origin[1]) * axis[1] + (point[2] - origin[2]) * axis[2];
  return [point[0] + axis[0] * along * (factor - 1), point[1] + axis[1] * along * (factor - 1), point[2] + axis[2] * along * (factor - 1)];
}

/** 🙅️ Refuses a parameter value this kernel cannot build. */
export function refuseUnsupported(en: string, de: string): never {
  throw new CommitRefusal(`This kernel cannot build ${en}.`, `Dieser Kern kann ${de} nicht erzeugen.`);
}
