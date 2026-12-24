/** 🎰️ Interaction and action specs: states, transitions, effects, display items, engagement controls, and their parsers and compilers. */
import { ephemeralWeakMap } from "@semio-tech/framework";
import type { Vec3 } from "@semio-tech/framework-3d-js";
import type { SpatialPreviewKernel } from "../../🗺️spatial/🟦️.ts";
import { MODEL_ENTITY_KINDS, type SelectionSpec } from "../🪪️selection/🟦️.ts";
import type { PathTarget } from "../🗺️paths/🟦️.ts";
import { readPathTarget, writePathTarget, clearPathTarget, type Expr, type ExprEnv, evalExpr, evalGuard, isExpr, truthy, type ExprDefinition } from "../🧮️expressions/🟦️.ts";
import type { ModelEntityKind } from "../🟦️.ts";
import { type LocalizedLabel, parseLocalizedLabel } from "../🏷️localized-label/🟦️.ts";

//#region 🪪️Selection
/** 🧭️ Active `selection` block for `state`, or `null` when unrestricted. */
export function getActiveSelectionSpec(
  spec: {
    readonly machine: {
      readonly states: readonly { readonly name: string; readonly selection?: SelectionSpec }[];
    };
  },
  state: string,
): SelectionSpec | null {
  const st = spec.machine.states.find((s) => s.name === state);
  const s = st?.selection;
  return s ?? null;
}

/** ✅️ Whether Enter/Space can fire a guarded `confirm` transition in `state`. */
export function interactionCanConfirmSelection(spec: InteractionSpec, state: string, ctx: Record<string, unknown>, preview: SpatialPreviewKernel): boolean {
  if (!getActiveSelectionSpec(spec, state)) return false;
  const handler = spec.machine.states.find((s) => s.name === state)?.on?.find((h) => h.event === "confirm");
  if (!handler) return false;
  for (const tr of handler.transitions) {
    if (typeof tr.key !== "string" || tr.key.length === 0) continue;
    if (tr.guard) {
      const g = lookupGuard(spec, tr.guard);
      if (!g || !evalGuard(g, { context: ctx, preview, definitions: interactionDefinitions(spec) })) continue;
    }
    return true;
  }
  return false;
}
// #endregion 🪪️Selection

// #region 📜️Spec
const DEFINITION_NAME_LIMIT = 28;
/** 🔁️ Whether a commit restarts its tool, judged against the context of that commit. */
export function commitRepeats(repeat: InteractionSpec["commit"]["repeat"], env: ExprEnv): boolean {
  return typeof repeat === "boolean" || repeat === undefined ? repeat === true : truthy(evalExpr(repeat, env));
}

/** 🕹️ A drag axis: where it starts and its unit direction. */
export interface PointerAxis {
  readonly origin: Vec3;
  readonly axis: Vec3;
}

/** 🕹️ The drag axis of `state`, or null where the state declares none or an operand is missing. */
export function statePointerAxis(spec: InteractionSpec, state: string, env: ExprEnv): PointerAxis | null {
  const declared = spec.machine.states.find((row) => row.name === state)?.pointerAxis;
  if (!declared) return null;
  const vector = (expr: Expr): Vec3 | null => {
    const value = evalExpr(expr, env);
    return Array.isArray(value) && value.length === 3 && value.every((part) => typeof part === "number" && Number.isFinite(part)) ? (value as unknown as Vec3) : null;
  };
  const [origin, direction] = [vector(declared.origin), vector(declared.direction)];
  const length = direction ? Math.hypot(...direction) : 0;
  return origin && direction && length > 0 ? { origin, axis: [direction[0] / length, direction[1] / length, direction[2] / length] } : null;
}

/** 🔢️ A positive 32-bit number naming one drag axis, stable while the axis stays the same; pointer events carry it. */
export function pointerAxisRevision(drag: PointerAxis | null): number {
  if (!drag) return 0;
  let hash = 0x811c9dc5;
  for (const char of JSON.stringify([drag.origin, drag.axis])) hash = Math.imul(hash ^ char.charCodeAt(0), 0x01000193);
  return hash >>> 0 || 1;
}

/** 🧲️ The point of the drag axis level with `point`: the origin plus the point's signed share along the axis. */
export function alongAxis(point: Vec3, drag: PointerAxis): Vec3 {
  const share = [0, 1, 2].reduce((sum, at) => sum + (point[at]! - drag.origin[at]!) * drag.axis[at]!, 0);
  return [drag.origin[0] + drag.axis[0] * share, drag.origin[1] + drag.axis[1] * share, drag.origin[2] + drag.axis[2] * share];
}

/** 🔤️ The definition names that are too long, or number a name that exists bare or with a smaller number. */
export function brokenDefinitionNames(names: ReadonlySet<string>): readonly string[] {
  return [...names].filter((name) => {
    const numbered = /^(.*?\D)(\d+)$/.exec(name);
    if (name.length > DEFINITION_NAME_LIMIT) return true;
    if (!numbered || Number(numbered[2]) < 2) return false;
    return names.has(numbered[1]!) || Array.from({ length: Number(numbered[2]) }, (_, n) => `${numbered[1]}${n}`).some((other) => names.has(other));
  });
}

/** ⌨️ The states whose transition keys would start a typed value or stand for two events. */
export function brokenKeyStates(states: readonly { readonly name: string; readonly on?: readonly { readonly event: string; readonly transitions: readonly { readonly key?: string }[] }[] }[]): readonly string[] {
  return states.flatMap((state) => {
    const events = new Map<string, string>();
    const broken = (state.on ?? []).some((handler) => (handler.transitions ?? []).some(({ key }) => {
      if (!key) return false;
      const taken = events.get(key);
      events.set(key, handler.event);
      return /^[-.,0-9]$/.test(key) || (taken !== undefined && taken !== handler.event);
    }));
    return broken ? [state.name] : [];
  });
}

const NO_DEFINITION_VALUES: ReadonlyMap<string, Expr> = new Map();
const DEFINITION_MAPS = ephemeralWeakMap<readonly ExprDefinition[], ReadonlyMap<string, Expr>>("s.spatial-kernel.geometry.DEFINITION_MAPS");

/** 📎️ The named definitions of a document, for the environment of every pass over its expressions. */
export function interactionDefinitions(spec: InteractionSpec): ReadonlyMap<string, Expr> {
  if (!spec.definitions) return NO_DEFINITION_VALUES;
  let map = DEFINITION_MAPS.get(spec.definitions);
  if (!map) DEFINITION_MAPS.set(spec.definitions, (map = new Map(spec.definitions.map((entry) => [entry.name, entry.value]))));
  return map;
}

/** 📜️ Declared interaction-local context slots (`spatial.interaction/v1` `context`). */
export interface ContextFieldDecl {
  readonly name: string;
  readonly kind: "string" | "number" | "boolean" | "vec3" | "stringArray" | "unknown";
  readonly enumValues?: readonly string[];
}

/** 📜️ Named guard binding (`guards[]`). */
export interface NamedGuard {
  readonly name: string;
  readonly expr: Expr;
}

export interface TransitionSpec {
  readonly target?: string;
  readonly guard?: string;
  readonly transient?: boolean;
  readonly effects?: readonly EffectSpec[];
  readonly key?: string;
  readonly label?: LocalizedLabel;
}

export type EffectSpec =
  | { readonly mutation: "assign"; readonly target: PathTarget; readonly value: Expr }
  | { readonly mutation: "scene.wires"; readonly selection: Expr; readonly assignTo: PathTarget }
  | { readonly mutation: "scene.edgeBlend"; readonly selection: Expr; readonly shape: "fillet" | "chamfer"; readonly assignTo: PathTarget }
  | { readonly mutation: "clear"; readonly target: PathTarget }
  | { readonly mutation: "append"; readonly target: PathTarget; readonly value: Expr }
  | { readonly mutation: "emit"; readonly event: { readonly kind: string } }
  | { readonly mutation: "raise"; readonly event: string }
  | { readonly mutation: "openTransaction" }
  | { readonly mutation: "commitTransaction" }
  | { readonly mutation: "rollbackTransaction" }
  | { readonly mutation: "requestPreview" }
  | { readonly mutation: "kernel.query"; readonly query: string; readonly assignTo: PathTarget; readonly params?: Record<string, Expr> }
  | { readonly mutation: "resolveEditable" }
  | { readonly mutation: "setDiagnostic"; readonly severity: "info" | "warning" | "error"; readonly code: string; readonly message: string }
  | { readonly mutation: "clearDiagnostic"; readonly code: string }
  | { readonly mutation: "action"; readonly action: string; readonly params?: Record<string, Expr> }
  | { readonly mutation: "scene.snap"; readonly point: Expr; readonly assignTo: PathTarget; readonly tolerance: Expr }
  | { readonly mutation: "scene.host"; readonly point: Expr; readonly typologies: readonly string[]; readonly tolerance: Expr; readonly by?: "footprint"; readonly below?: Expr; readonly above?: Expr; readonly assignTo: PathTarget }
  | {
      readonly mutation: "interaction.call";
      readonly interaction: string;
      readonly inputs?: Record<string, Expr>;
      readonly outputs?: readonly InteractionOutputBinding[] | Record<string, unknown>;
    };

/** 📞️ Maps host context paths from expressions evaluated against the child session context. */
export interface InteractionOutputBinding {
  readonly target: PathTarget;
  readonly value: Expr;
}

function interactionOutputBindings(outputs: readonly InteractionOutputBinding[] | Record<string, unknown> | undefined): readonly InteractionOutputBinding[] | undefined {
  if (!outputs) return undefined;
  if (Array.isArray(outputs)) return outputs;
  return Object.entries(outputs).map(([hostKey, childKey]) => ({
    target: { root: "context", segments: [{ kind: "field", name: hostKey }] },
    value: { kind: "path", root: "context", segments: [{ kind: "field", name: String(childKey) }] },
  }));
}

export interface EventHandlerSpec {
  readonly event: string;
  readonly transitions: readonly TransitionSpec[];
}

export interface StateDefSpec {
  readonly name: string;
  readonly final?: boolean;
  readonly selection?: SelectionSpec;
  /** 🕹️ The line the pointer of a height or distance drag moves on in this state. */
  readonly pointerAxis?: { readonly origin: Expr; readonly direction: Expr };
  /** 🤏️ Letting go after a press and a drag is the next click in this state. */
  readonly release?: "click";
  readonly on?: readonly EventHandlerSpec[];
}

/** 📏️ The physical quantity that decides how a live value is formatted. */
export const DISPLAY_QUANTITIES = ["length", "angle", "area", "volume", "count", "slope", "ratio", "energy", "plain"] as const;
export type DisplayQuantity = (typeof DISPLAY_QUANTITIES)[number];

/** 🚦️ The meaning a live value carries; renderers convey it with words as well as colour. */
export const DISPLAY_TONES = ["neutral", "good", "warning", "error"] as const;
export type DisplayTone = (typeof DISPLAY_TONES)[number];

/** 🔣️ One `{name}` placeholder of a label. */
export interface DisplayValueSpec {
  readonly value: Expr;
  readonly quantity: DisplayQuantity;
  readonly precision?: number;
}

/** 🧾️ One row of the live information panel. */
export interface DisplayReadoutRowSpec extends DisplayValueSpec {
  readonly id: string;
  readonly label: LocalizedLabel;
  readonly tone?: Expr;
}

export type DisplayItemSpec =
  | { readonly kind: "point"; readonly id: string; readonly role?: string; readonly position: Expr }
  | { readonly kind: "label"; readonly id: string; readonly role?: string; readonly text: LocalizedLabel; readonly position: Expr; readonly values?: Readonly<Record<string, DisplayValueSpec>>; readonly tone?: Expr; readonly when?: string }
  | { readonly kind: "segment"; readonly id: string; readonly role?: string; readonly from: Expr; readonly to: Expr }
  | { readonly kind: "linear-handle"; readonly id: string; readonly role?: string; readonly axis: Vec3; readonly origin: Expr }
  | { readonly kind: "box-preview"; readonly id: string; readonly role?: string; readonly cornerA: Expr; readonly cornerB: Expr; readonly height: Expr; readonly yaw?: Expr }
  | {
      readonly kind: "preview";
      readonly id: string;
      readonly role?: string;
      readonly previewKind: string;
      readonly params?: Record<string, Expr>;
    }
  | {
      readonly kind: "entity-highlight";
      readonly id: string;
      readonly role?: string;
      readonly geometryEntityKind: ModelEntityKind;
      readonly entityId: Expr;
    }
  | { readonly kind: "curve"; readonly id: string; readonly role?: string }
  | { readonly kind: "mesh"; readonly id: string; readonly role?: string }
  | { readonly kind: "dimension"; readonly id: string; readonly role?: string; readonly from: Expr; readonly to: Expr; readonly offset: Expr; readonly value?: Expr; readonly quantity: DisplayQuantity; readonly precision?: number; readonly tone?: Expr }
  | { readonly kind: "angle"; readonly id: string; readonly role?: string; readonly center: Expr; readonly from: Expr; readonly to: Expr; readonly sweep?: Expr; readonly tone?: Expr }
  | { readonly kind: "markers"; readonly id: string; readonly role?: string; readonly items: Expr }
  | { readonly kind: "blend-outline"; readonly id: string; readonly role?: string; readonly selection: Expr; readonly shape: "fillet" | "chamfer"; readonly size: Expr; readonly tone?: Expr }
  | { readonly kind: "result"; readonly id: string; readonly role?: string }
  | { readonly kind: "polyline"; readonly id: string; readonly role?: string; readonly points: Expr; readonly closed: boolean; readonly filled: boolean; readonly tone?: Expr }
  | { readonly kind: "parts"; readonly id: string; readonly role?: string; readonly parts: Expr; readonly height?: Expr; readonly tone?: Expr }
  | { readonly kind: "readout"; readonly id: string; readonly role?: string; readonly rows: readonly DisplayReadoutRowSpec[] }
  | { readonly kind: "snap"; readonly id: string; readonly role?: string; readonly position: Expr; readonly snapKind: Expr };

export type CommitOperationSpec = {
  readonly kind: "action";
  readonly action: string;
  readonly params?: Record<string, Expr>;
};

/** 📜️ Parsed static interaction document (`spatial.interaction/v1`). */
export interface InteractionSpec {
  readonly schema: "spatial.interaction";
  readonly id: string;
  readonly version: string;
  readonly label?: LocalizedLabel;
  readonly context?: { readonly fields: readonly ContextFieldDecl[] };
  readonly requires?: Record<string, unknown>;
  readonly guards?: readonly NamedGuard[];
  readonly definitions?: readonly ExprDefinition[];
  readonly machine: {
    readonly initial: string;
    readonly states: readonly StateDefSpec[];
  };
  readonly display?: {
    readonly states?: readonly { readonly state: string; readonly items: readonly DisplayItemSpec[] }[];
  };
  readonly interaction?: InteractionSpatialConfig;
  readonly commit: {
    readonly when?: string;
    readonly fromStates?: readonly string[];
    /** 🔁️ Restart the same tool after a commit while true or while the expression holds; each commit stays its own undo step. */
    readonly repeat?: boolean | Expr;
    /** 🧳️ The context fields a repeated tool keeps. */
    readonly carry?: readonly string[];
    readonly operation: CommitOperationSpec;
  };
  /** 📞️ `standalone` (default) for hosts; `callable` only via `interaction.call`. */
  readonly invocation?: InteractionInvocation;
  /** 🏷️ Typology object created when this interaction commits geometry. */
  readonly produces?: { readonly typology: string };
}

/** 📞️ How hosts may start an interaction (`standalone` vs nested-only `callable`). */
export type InteractionInvocation = "standalone" | "callable";

/** 🎛️ Engagement control kind declared on {@link InteractionLengthEntrySpec} / {@link InteractionScalarEntrySpec}. */
export type InteractionEngagementControlKind = "slider" | "stepper" | "ring";

/** 🎛️ Optional engagement control parameters on numeric interaction entries. */
export interface InteractionEngagementEntryControl {
  readonly control?: InteractionEngagementControlKind;
  readonly min?: number;
  readonly max?: number;
  readonly step?: number;
  readonly unit?: string;
  readonly default?: number;
}

/** 📏️ One rubber-band state where REPL digits clamp distance along the cursor ray. */
export interface InteractionLengthEntrySpec extends InteractionEngagementEntryControl {
  readonly state: string;
  /** 🚦️ Guard name; the row is offered only while it holds. */
  readonly when?: string;
  readonly anchor: string;
  readonly field: string;
  /** ✅️ Host commit on Enter/Space (`pointer.down` default, `confirm` for scalar-like steps). */
  readonly commit?: "pointer.down" | "confirm";
}

/** 🔢️ One state where REPL digits set a scalar context field live (`set.height`, `set.radius`, …). */
export interface InteractionScalarEntrySpec extends InteractionEngagementEntryControl {
  readonly state: string;
  /** 🚦️ Guard name; the row is offered only while it holds. */
  readonly when?: string;
  readonly event: string;
  readonly field: string;
  /** ✅️ Host commit on Enter/Space (defaults to `confirm`). */
  readonly commit?: "pointer.down" | "confirm";
  /** 📍️ Context path to Vec3 for axis XY (Z from `axisFloor` when set). */
  readonly axisAnchor?: string;
  /** 📍️ Context path to Vec3 whose Z is the axis floor (defaults to `axisAnchor`). */
  readonly axisFloor?: string;
  readonly axis?: readonly [number, number, number];
}

/** 🎚️ Resolved numeric engagement control for one interaction state. */
export interface ResolvedInteractionEngagementNumericControl {
  readonly kind: "slider" | "stepper";
  readonly label: LocalizedLabel;
  readonly value: number;
  readonly min: number;
  readonly max?: number;
  readonly step: number;
  readonly unit?: string;
}

/** 🧫️ Resolved ring engagement control for one interaction state. */
export interface ResolvedInteractionEngagementRingControl {
  readonly kind: "ring";
  readonly label: LocalizedLabel;
  readonly value?: string;
  readonly options: readonly { readonly id: string; readonly label: LocalizedLabel }[];
  readonly min: number;
  readonly max: number;
  readonly step: number;
}

/** 🎛️ Resolved engagement control descriptor for {@link interactionControlForState}. */
export type ResolvedInteractionEngagementControl = ResolvedInteractionEngagementNumericControl | ResolvedInteractionEngagementRingControl;

/** 🎮️ Host + viewport hints for spatial picking (declared per interaction). */
export interface InteractionSpatialConfig {
  readonly spatialGroundPick?: boolean;
  readonly pickDisabledStates?: readonly string[];
  readonly groundPointerMoveStates?: readonly string[];
  readonly heightDragStates?: readonly string[];
  readonly verticalRodStates?: readonly string[];
  readonly heightConfirmState?: string | null;
  readonly lengthEntry?: readonly InteractionLengthEntrySpec[];
  readonly scalarEntry?: readonly InteractionScalarEntrySpec[];
}

/** 📞️ Resolved invocation for an interaction document. */
export function interactionInvocation(spec: InteractionSpec): InteractionInvocation {
  if (spec.invocation === "callable" || spec.invocation === "standalone") return spec.invocation;
  return "standalone";
}

/** 📞️ True when an interaction must not be started standalone by hosts. */
export function isCallableOnlyInteraction(spec: InteractionSpec): boolean {
  return interactionInvocation(spec) === "callable";
}

const isRecordValue = (raw: unknown): raw is Record<string, unknown> => Boolean(raw) && typeof raw === "object" && !Array.isArray(raw);
const isQuantity = (raw: unknown): boolean => (DISPLAY_QUANTITIES as readonly unknown[]).includes(raw);
type AdmitExpr = (raw: unknown) => boolean;
const optionalExpr = (raw: unknown, isExpr: AdmitExpr): boolean => raw === undefined || isExpr(raw);
const exprRecord = (raw: unknown, isExpr: AdmitExpr): boolean => raw === undefined || (isRecordValue(raw) && Object.values(raw).every(isExpr));
const isPathTargetRaw = (raw: unknown): boolean => isRecordValue(raw) && typeof raw.root === "string" && Array.isArray(raw.segments);
const isPrecision = (raw: unknown): boolean => raw === undefined || (Number.isInteger(raw) && (raw as number) >= 0 && (raw as number) <= 12);
const isValueSpec = (raw: unknown, isExpr: AdmitExpr): boolean => isRecordValue(raw) && isExpr(raw.value) && isQuantity(raw.quantity) && isPrecision(raw.precision);

const DISPLAY_ITEM_CHECKS: Readonly<Record<DisplayItemSpec["kind"], (item: Record<string, unknown>, isExpr: AdmitExpr) => boolean>> = {
  point: (it, isExpr) => isExpr(it.position),
  label: (it, isExpr) => parseLocalizedLabel(it.text) !== null && isExpr(it.position) && optionalExpr(it.tone, isExpr) && (it.values === undefined || (isRecordValue(it.values) && Object.values(it.values).every((value) => isValueSpec(value, isExpr)))),
  segment: (it, isExpr) => isExpr(it.from) && isExpr(it.to),
  "linear-handle": (it, isExpr) => Array.isArray(it.axis) && isExpr(it.origin),
  "box-preview": (it, isExpr) => isExpr(it.cornerA) && isExpr(it.cornerB) && isExpr(it.height) && optionalExpr(it.yaw, isExpr),
  preview: (it, isExpr) => exprRecord(it.params, isExpr),
  "entity-highlight": (it, isExpr) => typeof it.geometryEntityKind === "string" && isExpr(it.entityId),
  curve: () => true,
  mesh: () => true,
  dimension: (it, isExpr) => isExpr(it.from) && isExpr(it.to) && isExpr(it.offset) && optionalExpr(it.value, isExpr) && isQuantity(it.quantity) && isPrecision(it.precision) && optionalExpr(it.tone, isExpr),
  angle: (it, isExpr) => isExpr(it.center) && isExpr(it.from) && isExpr(it.to) && optionalExpr(it.sweep, isExpr) && optionalExpr(it.tone, isExpr),
  markers: (it, isExpr) => isExpr(it.items),
  result: () => true,
  "blend-outline": (it, isExpr) => isExpr(it.selection) && (it.shape === "fillet" || it.shape === "chamfer") && isExpr(it.size) && optionalExpr(it.tone, isExpr),
  polyline: (it, isExpr) => isExpr(it.points) && typeof it.closed === "boolean" && typeof it.filled === "boolean" && optionalExpr(it.tone, isExpr),
  parts: (it, isExpr) => isExpr(it.parts) && optionalExpr(it.height, isExpr) && optionalExpr(it.tone, isExpr),
  readout: (it, isExpr) => Array.isArray(it.rows) && it.rows.every((row) => isValueSpec(row, isExpr) && typeof row.id === "string" && parseLocalizedLabel(row.label) !== null && optionalExpr(row.tone, isExpr)),
  snap: (it, isExpr) => isExpr(it.position) && isExpr(it.snapKind),
};

function isDisplayItemRaw(raw: unknown, isExpr: AdmitExpr): boolean {
  if (!isRecordValue(raw) || typeof raw.id !== "string" || typeof raw.kind !== "string") return false;
  return Object.prototype.hasOwnProperty.call(DISPLAY_ITEM_CHECKS, raw.kind) && DISPLAY_ITEM_CHECKS[raw.kind as DisplayItemSpec["kind"]](raw, isExpr);
}

function isEffectRaw(raw: unknown, isExpr: AdmitExpr): boolean {
  if (!isRecordValue(raw)) return false;
  switch (raw.mutation) {
    case "assign":
    case "append":
      return isPathTargetRaw(raw.target) && isExpr(raw.value);
    case "clear":
      return isPathTargetRaw(raw.target);
    case "scene.wires":
      return isExpr(raw.selection) && isPathTargetRaw(raw.assignTo);
    case "scene.edgeBlend":
      return isExpr(raw.selection) && (raw.shape === "fillet" || raw.shape === "chamfer") && isPathTargetRaw(raw.assignTo);
    case "action":
      return typeof raw.action === "string" && exprRecord(raw.params, isExpr);
    case "scene.snap":
      return isExpr(raw.point) && isExpr(raw.tolerance) && isPathTargetRaw(raw.assignTo);
    case "scene.host":
      return isExpr(raw.point) && isExpr(raw.tolerance) && isPathTargetRaw(raw.assignTo) && Array.isArray(raw.typologies) && raw.typologies.length > 0 && raw.typologies.every((t) => typeof t === "string") && (raw.by === undefined || raw.by === "footprint") && (raw.below === undefined || isExpr(raw.below)) && (raw.above === undefined || (raw.below === undefined && isExpr(raw.above)));
    case "interaction.call":
      return typeof raw.interaction === "string" && exprRecord(raw.inputs, isExpr) && (!Array.isArray(raw.outputs) || raw.outputs.every((row) => isRecordValue(row) && isExpr(row.value)));
    case "emit":
    case "raise":
    case "openTransaction":
    case "commitTransaction":
    case "rollbackTransaction":
    case "requestPreview":
    case "kernel.query":
    case "resolveEditable":
    case "setDiagnostic":
    case "clearDiagnostic":
      return true;
    default:
      return false;
  }
}

function guardNames(spec: InteractionSpec): Set<string> {
  return new Set((spec.guards ?? []).map((g) => g.name));
}

/** 📜️ Resolves a named guard's `Expr` from `spec.guards`. */
function lookupGuard(spec: InteractionSpec, name: string): Expr | null {
  return spec.guards?.find((g) => g.name === name)?.expr ?? null;
}

function findState(spec: InteractionSpec, name: string): StateDefSpec | undefined {
  return spec.machine.states.find((s) => s.name === name);
}

/** 🏁️ True when `state` is marked `final` on the interaction machine. */
export function isFinalInteractionState(spec: InteractionSpec, state: string): boolean {
  return Boolean(findState(spec, state)?.final);
}

function listFinalInteractionStates(spec: InteractionSpec): string[] {
  return spec.machine.states.filter((s) => s.final).map((s) => s.name);
}

function normalizeInteractionCallEffectRaw(fx: Record<string, unknown>): boolean {
  if (fx.operation !== "interaction.call" || typeof fx.interaction !== "string") return false;
  const outputs = fx.outputs;
  if (outputs === undefined) return true;
  if (Array.isArray(outputs)) return outputs.every((row) => row && typeof row === "object" && "target" in (row as object) && "value" in (row as object));
  if (outputs && typeof outputs === "object") {
    fx.outputs = Object.entries(outputs as Record<string, unknown>).map(([hostKey, childKey]) => ({
      target: { root: "context", segments: [{ kind: "field", name: hostKey }] },
      value: { kind: "path", root: "context", segments: [{ kind: "field", name: String(childKey) }] },
    }));
    return true;
  }
  return false;
}

function normalizeInteractionDocumentRaw(r: Record<string, unknown>): void {
  const spatial = r.interaction;
  if (spatial && typeof spatial === "object" && (spatial as Record<string, unknown>).callableOnly === true) {
    r.invocation = "callable";
    delete (spatial as Record<string, unknown>).callableOnly;
  }
  const machine = r.machine;
  if (!machine || typeof machine !== "object") return;
  const states = (machine as Record<string, unknown>).states;
  if (!Array.isArray(states)) return;
  for (const st of states) {
    if (!st || typeof st !== "object") continue;
    const on = (st as Record<string, unknown>).on;
    if (!Array.isArray(on)) continue;
    for (const h of on) {
      if (!h || typeof h !== "object") continue;
      const transitions = (h as Record<string, unknown>).transitions;
      if (!Array.isArray(transitions)) continue;
      for (const tr of transitions) {
        if (!tr || typeof tr !== "object") continue;
        const effects = (tr as Record<string, unknown>).effects;
        if (!Array.isArray(effects)) continue;
        for (const eff of effects) {
          if (!eff || typeof eff !== "object") continue;
          if (!normalizeInteractionCallEffectRaw(eff as Record<string, unknown>)) return;
        }
      }
    }
  }
}

/** 📞️ Writes child session values onto host context using declarative output bindings. */
export function mergeInteractionCallOutputs(hostContext: Record<string, unknown>, childContext: Record<string, unknown>, outputs: readonly InteractionOutputBinding[] | Record<string, unknown> | undefined, definitions?: ReadonlyMap<string, Expr>): void {
  const bindings = interactionOutputBindings(outputs);
  if (!bindings?.length) return;
  for (const row of bindings) {
    const childEnv: ExprEnv = { context: childContext, event: { kind: "interaction.return" }, definitions };
    writePathTarget(row.target, { ...childEnv, context: hostContext }, evalExpr(row.value, childEnv));
  }
}

/** 🧾️ Validates and returns an `InteractionSpec` or `null` when malformed. */
export function parseInteractionSpec(raw: unknown): InteractionSpec | null {
  if (!raw || typeof raw !== "object") return null;
  const r = structuredClone(raw) as Record<string, unknown>;
  if (r.schema !== "spatial.interaction") return null;
  if (typeof r.id !== "string" || typeof r.version !== "string") return null;
  if (r.label !== undefined && parseLocalizedLabel(r.label) === null) return null;
  const machine = r.machine;
  if (!machine || typeof machine !== "object") return null;
  const m = machine as Record<string, unknown>;
  if (typeof m.initial !== "string" || !Array.isArray(m.states)) return null;
  const states = m.states as unknown[];
  const definitionNames = new Set<string>();
  const admit: AdmitExpr = (node) => isExpr(node, definitionNames);
  if (r.definitions !== undefined) {
    if (!Array.isArray(r.definitions)) return null;
    for (const entry of r.definitions as unknown[]) {
      if (!isRecordValue(entry) || typeof entry.name !== "string" || entry.name.length === 0 || definitionNames.has(entry.name) || !admit(entry.value)) return null;
      definitionNames.add(entry.name);
    }
  }
  if (brokenDefinitionNames(definitionNames).length > 0) return null;
  const names = new Set<string>();
  for (const st of states) {
    if (!st || typeof st !== "object") return null;
    const s = st as Record<string, unknown>;
    if (typeof s.name !== "string" || s.name.length === 0) return null;
    if (names.has(s.name)) return null;
    names.add(s.name);
    if (s.release !== undefined && s.release !== "click") return null;
    const drag = s.pointerAxis;
    if (drag !== undefined && !(isRecordValue(drag) && drag.origin !== undefined && drag.direction !== undefined && admit(drag.origin) && admit(drag.direction))) return null;
    const sel = s.selection;
    if (sel) {
      if (typeof sel !== "object") return null;
      const acc = (sel as Record<string, unknown>).accept;
      if (!Array.isArray(acc) || acc.length === 0) return null;
      for (const k of acc) {
        if (typeof k !== "string" || !MODEL_ENTITY_KINDS.has(k)) return null;
      }
    }
    const on = s.on;
    if (on !== undefined) {
      if (!Array.isArray(on)) return null;
      for (const h of on) {
        if (!h || typeof h !== "object") return null;
        const he = h as Record<string, unknown>;
        if (typeof he.event !== "string" || !Array.isArray(he.transitions)) return null;
        for (const tr of he.transitions as unknown[]) {
          if (!tr || typeof tr !== "object") return null;
          const t = tr as Record<string, unknown>;
          if (t.effects !== undefined && !(Array.isArray(t.effects) && t.effects.every((effect) => isEffectRaw(effect, admit)))) return null;
          if (t.actions !== undefined) return null;
        }
      }
    }
  }
  if (!names.has(m.initial as string)) return null;
  const commit = r.commit;
  if (!commit || typeof commit !== "object") return null;
  const c = commit as Record<string, unknown>;
  const operation = c.operation;
  if (!operation || typeof operation !== "object") return null;
  const o = operation as Record<string, unknown>;
  if (o.kind !== "action" || typeof o.action !== "string") return null;
  if (r.invocation !== undefined && r.invocation !== "standalone" && r.invocation !== "callable") return null;
  if (!exprRecord(o.params, admit)) return null;
  if (c.outputDataPath !== undefined) return null;
  if (c.repeat !== undefined && typeof c.repeat !== "boolean" && !admit(c.repeat)) return null;
  if (c.carry !== undefined && !(c.repeat !== undefined && c.repeat !== false && Array.isArray(c.carry) && c.carry.every((field) => typeof field === "string" && field.length > 0))) return null;
  if (r.guards !== undefined && !(Array.isArray(r.guards) && r.guards.every((g) => isRecordValue(g) && typeof g.name === "string" && admit(g.expr)))) return null;
  const display = r.display as { readonly states?: unknown } | undefined;
  if (display?.states !== undefined && !(Array.isArray(display.states) && display.states.every((row) => isRecordValue(row) && Array.isArray(row.items) && row.items.every((item) => isDisplayItemRaw(item, admit))))) return null;
  normalizeInteractionDocumentRaw(r);
  const spec = r as unknown as InteractionSpec;
  const gn = guardNames(spec);
  if (c.when !== undefined && typeof c.when === "string" && !gn.has(c.when)) return null;
  if (spec.display?.states?.some((row) => row.items.some((item) => item.kind === "label" && item.when !== undefined && item.role !== "prompt"))) return null;
  if (brokenKeyStates(spec.machine.states).length > 0) return null;
  for (const row of [...(spec.interaction?.lengthEntry ?? []), ...(spec.interaction?.scalarEntry ?? [])]) {
    if (row.when !== undefined && !gn.has(row.when)) return null;
  }
  for (const st of spec.machine.states) {
    for (const h of st.on ?? []) {
      for (const tr of h.transitions) {
        if (tr.guard !== undefined && typeof tr.guard === "string" && !gn.has(tr.guard)) return null;
      }
    }
  }
  return spec;
}

const COMPILED_INITIAL_CONTEXTS = ephemeralWeakMap<InteractionSpec, Record<string, unknown>>("s.spatial-kernel.geometry.COMPILED_INITIAL_CONTEXTS");

function initialStartTransition(spec: InteractionSpec): TransitionSpec | null {
  const initial = findState(spec, spec.machine.initial);
  const handler = initial?.on?.find((h) => h.event === "start");
  const transition = handler?.transitions[0];
  return transition?.target ? transition : null;
}

function staticInitialContext(spec: InteractionSpec, transition: TransitionSpec | null): Record<string, unknown> {
  const context: Record<string, unknown> = {};
  if (!transition?.effects) return context;
  for (const effect of transition.effects) {
    if (effect.mutation === "interaction.call") continue;
    const env: ExprEnv = { context, event: { kind: "start" }, definitions: interactionDefinitions(spec) };
    if (effect.mutation === "assign") writePathTarget(effect.target, env, evalExpr(effect.value, env));
    else if (effect.mutation === "clear") clearPathTarget(effect.target, env);
    else if (effect.mutation === "append") {
      const cur = readPathTarget(effect.target, env);
      const next = Array.isArray(cur) ? [...cur, evalExpr(effect.value, env)] : [evalExpr(effect.value, env)];
      writePathTarget(effect.target, env, next);
    }
  }
  return context;
}

function compileInitialState(spec: InteractionSpec, transition: TransitionSpec | null): InteractionSpec {
  if (!transition?.target) return spec;
  return {
    ...spec,
    machine: {
      ...spec.machine,
      initial: transition.target,
    },
  };
}

/** 📜️ Scripted commands that end in `committed` should commit from that state, not missing `ready`. */
function normalizeCommitFromStates(spec: InteractionSpec): InteractionSpec {
  const finals = listFinalInteractionStates(spec);
  const hasReady = spec.machine.states.some((s) => s.name === "ready");
  if (hasReady || finals.length === 0) return spec;
  const from = spec.commit.fromStates;
  const onlyReady = !from || (from.length === 1 && from[0] === "ready");
  if (!onlyReady) return spec;
  const fromStates = finals.includes("committed") ? ["committed"] : finals;
  return { ...spec, commit: { ...spec.commit, fromStates } };
}

export function initialContextForSpec(spec: InteractionSpec): Record<string, unknown> {
  return structuredClone(COMPILED_INITIAL_CONTEXTS.get(spec) ?? {});
}

/** 🧭️ Normalizes a parsed interaction so runtime sessions begin in the first active state. */
export function compileInteraction(spec: InteractionSpec): InteractionSpec {
  const start = initialStartTransition(spec);
  if (!start) {
    const normalized = normalizeCommitFromStates(spec);
    if (!COMPILED_INITIAL_CONTEXTS.has(normalized)) COMPILED_INITIAL_CONTEXTS.set(normalized, {});
    return normalized;
  }
  const compiled = normalizeCommitFromStates(compileInitialState(spec, start));
  COMPILED_INITIAL_CONTEXTS.set(compiled, staticInitialContext(spec, start));
  return compiled;
}

/** 🧾️ Declared shape of one `spatial.action/v1` step-spec parameter. */
export interface ActionParameterSpec {
  readonly kind: "string" | "number" | "boolean" | "vec3" | "stringArray" | "unknown";
}

/** 🧾️ One headless step of a parsed `spatial.action/v1` document. */
export type ActionStepSpec =
  | { readonly operation: "let"; readonly name: string; readonly value: Expr }
  | { readonly operation: "setContext"; readonly values: Record<string, Expr> }
  | { readonly operation: "deleteContext"; readonly keys: readonly string[] }
  | { readonly operation: "kernel.call"; readonly function: string; readonly args?: Record<string, Expr>; readonly assignTo?: string }
  | { readonly operation: "guard"; readonly condition: Expr; readonly message?: string }
  | { readonly operation: "return"; readonly diff?: Expr; readonly data?: Expr; readonly patch?: Expr; readonly result?: Expr };

/** 🧾️ Parsed data-only `spatial.action/v1` document. */
export interface ActionSpec {
  readonly schema: "spatial.action";
  readonly id: string;
  readonly version: string;
  readonly label?: LocalizedLabel;
  readonly args?: Record<string, unknown>;
  readonly parameters?: Record<string, ActionParameterSpec>;
  readonly variables?: readonly { readonly name: string; readonly value: Expr }[];
  readonly steps: readonly ActionStepSpec[];
}

function hasExecutableActionField(raw: Record<string, unknown>): boolean {
  for (const key of ["run", "code", "function", "handler", "script"]) {
    if (key in raw) return true;
  }
  return false;
}

function isActionStepSpec(raw: unknown): raw is ActionStepSpec {
  if (!raw || typeof raw !== "object") return false;
  const r = raw as Record<string, unknown>;
  if (typeof r.operation !== "string") return false;
  if (r.operation === "let") return typeof r.name === "string" && Boolean(r.value);
  if (r.operation === "setContext") return Boolean(r.values) && typeof r.values === "object" && !Array.isArray(r.values);
  if (r.operation === "deleteContext") return Array.isArray(r.keys) && r.keys.every((k) => typeof k === "string");
  if (r.operation === "kernel.call") return typeof r.function === "string";
  if (r.operation === "guard") return Boolean(r.condition);
  if (r.operation === "return") return true;
  return false;
}

/** 🧾️ Parses a data-only `spatial.action/v1` document. */
export function parseActionSpec(raw: unknown): ActionSpec | null {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
  const r = structuredClone(raw) as Record<string, unknown>;
  if (hasExecutableActionField(r)) return null;
  if (r.schema !== "spatial.action") return null;
  if (typeof r.id !== "string" || r.id.length === 0 || typeof r.version !== "string") return null;
  if (r.label !== undefined && parseLocalizedLabel(r.label) === null) return null;
  if (r.args !== undefined && (!r.args || typeof r.args !== "object" || Array.isArray(r.args))) return null;
  if (!Array.isArray(r.steps) || r.steps.length === 0 || !r.steps.every(isActionStepSpec)) return null;
  const variables = r.variables;
  if (variables !== undefined) {
    if (!Array.isArray(variables)) return null;
    if (!variables.every((v) => v && typeof v === "object" && typeof (v as Record<string, unknown>).name === "string" && Boolean((v as Record<string, unknown>).value))) return null;
  }
  return r as unknown as ActionSpec;
}
// #endregion 📜️Spec
