// #region 🧲️Header
/** 🧭️ `@semio-tech/cad-js` — CAD domain module facet. See `cad/AGENTS.md`. */
import type { Vec3 } from "@semio-tech/framework/3d";

// #endregion 🧲️Header
import { DISPLAY_TONES, type DisplayItemSpec, type DisplayTone, type DisplayValueSpec, InteractionSpec, interactionDefinitions, statePointerAxis, pointerAxisRevision } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { localizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { type Expr, ExprEnv, evalExpr, evalGuard, finiteOrNull, pointListOrNull, vec3OrNull } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { SpatialPreviewKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { withResolvedInteractionPointsContext } from "./🧲️selection-targets/🟦️.ts";
import { CURSOR_RAW_CTX, POINTER_AXIS_PARALLEL_CTX, interactionLengthEntryForState, interactionScalarEntryForState, positiveHeightLock, positiveLengthLock, readInteractionContextVec3, SCALAR_AXIS_T_CTX, scalarEntryAxis, scalarEntryAxisBase } from "./🎰️interaction-state/🟦️.ts";
import { COMPUTING_RESULT, type DisplayItem, type DisplayModel, type DisplayReadoutRow, type DisplayValue, type LiveResult, parseBoxParts, plainTextOrNull } from "./🖼️display-model/🟦️.ts";
import { edgeBlendLines } from "./🎰️interaction-state/🎨️edge-blend/🧊️scene-solids/🟦️.ts";

// #region 📦️🎬️actions
// #region 🖼️Display
const SNAP_KINDS = new Set(["endpoint", "intersection", "midpoint", "center", "quadrant", "perpendicular", "tangent", "edge", "nearest", "grid"]);

function toneOf(expr: Expr | undefined, env: ExprEnv): { readonly tone?: DisplayTone } {
  if (!expr) return {};
  const tone = evalExpr(expr, env);
  return (DISPLAY_TONES as readonly unknown[]).includes(tone) ? { tone: tone as DisplayTone } : {};
}

function valueOf(spec: DisplayValueSpec, env: ExprEnv): DisplayValue | null {
  const raw = evalExpr(spec.value, env);
  const value = typeof raw === "boolean" ? raw : (finiteOrNull(raw) ?? (spec.quantity === "plain" ? plainTextOrNull(raw) : null));
  return value === null ? null : { value, quantity: spec.quantity, ...(spec.precision === undefined ? {} : { precision: spec.precision }) };
}

function angleBetween(center: Vec3, from: Vec3, to: Vec3): number | null {
  const a = [from[0] - center[0], from[1] - center[1], from[2] - center[2]] as const;
  const b = [to[0] - center[0], to[1] - center[1], to[2] - center[2]] as const;
  const cross = Math.hypot(a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]);
  if (Math.hypot(...a) <= 1e-9 || Math.hypot(...b) <= 1e-9) return null;
  return Math.atan2(cross, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]);
}

function sweptPoint(center: Vec3, from: Vec3, sweep: number): Vec3 {
  const [x, y] = [from[0] - center[0], from[1] - center[1]];
  return [center[0] + x * Math.cos(sweep) - y * Math.sin(sweep), center[1] + x * Math.sin(sweep) + y * Math.cos(sweep), from[2]];
}

/** 🖼️ The resolved params of one display item, or `null` when an operand is missing and the item is hidden. */
function displayParams(it: DisplayItemSpec, env: ExprEnv, model: Model | undefined, result: LiveResult): Record<string, unknown> | null | undefined {
  const point = (expr: Expr): Vec3 | null => vec3OrNull(evalExpr(expr, env)) as Vec3 | null;
  switch (it.kind) {
    case "point": {
      const position = point(it.position);
      return position && { position };
    }
    case "label": {
      const position = point(it.position);
      if (!position) return null;
      const values: Record<string, DisplayValue> = {};
      for (const [name, entry] of Object.entries(it.values ?? {})) {
        const value = valueOf(entry, env);
        if (!value) return null;
        values[name] = value;
      }
      return { text: it.text, position, ...(it.values ? { values } : {}), ...toneOf(it.tone, env) };
    }
    case "segment": {
      const from = point(it.from);
      const to = point(it.to);
      return from && to && { from, to };
    }
    case "linear-handle": {
      const origin = point(it.origin);
      return origin && { axis: [...it.axis], origin };
    }
    case "box-preview": {
      const cornerA = point(it.cornerA);
      const cornerB = point(it.cornerB);
      if (!cornerA || !cornerB) return null;
      const height = finiteOrNull(evalExpr(it.height, env));
      const yaw = it.yaw ? finiteOrNull(evalExpr(it.yaw, env)) : null;
      return { cornerA, cornerB, ...(height === null ? {} : { height }), ...(yaw === null ? {} : { yaw }) };
    }
    case "preview": {
      const params: Record<string, unknown> = { previewKind: it.previewKind };
      for (const [name, expr] of Object.entries(it.params ?? {})) {
        const value = evalExpr(expr, env);
        if (value !== null && value !== undefined) params[name] = value;
      }
      return params;
    }
    case "entity-highlight": {
      const raw = evalExpr(it.entityId, env);
      const isId = (id: unknown): id is string => typeof id === "string" && id.length > 0;
      const entityId = Array.isArray(raw) ? raw.filter(isId) : raw;
      return (Array.isArray(entityId) ? entityId.length > 0 : isId(entityId)) ? { geometryEntityKind: it.geometryEntityKind, entityId } : null;
    }
    case "markers": {
      const rows = evalExpr(it.items, env);
      const items = (Array.isArray(rows) ? rows : []).flatMap((row) => {
        const position = vec3OrNull((row as { position?: unknown } | null)?.position);
        const value = finiteOrNull((row as { value?: unknown } | null)?.value);
        return position && value !== null ? [{ position, value }] : [];
      });
      return items.length > 0 ? { items } : null;
    }
    case "blend-outline": {
      const lines = model ? edgeBlendLines(model, evalExpr(it.selection, env), it.shape, finiteOrNull(evalExpr(it.size, env))) : null;
      return lines && { lines, ...toneOf(it.tone, env) };
    }
    case "result": {
      const status = result.value.status;
      return result.lines?.length && status !== "refused" ? { lines: result.lines, ...(status === "computing" ? { tone: "warning" } : {}) } : null;
    }
    case "curve":
    case "mesh":
      return undefined;
    case "dimension": {
      const from = point(it.from);
      const to = point(it.to);
      if (!from || !to) return null;
      const raw = evalExpr(it.offset, env);
      const offset = finiteOrNull(raw) ?? vec3OrNull(raw);
      const value = it.value ? finiteOrNull(evalExpr(it.value, env)) : Math.hypot(to[0] - from[0], to[1] - from[1], to[2] - from[2]);
      return offset !== null && value !== null ? { from, to, offset, value, quantity: it.quantity, ...(it.precision === undefined ? {} : { precision: it.precision }), ...toneOf(it.tone, env) } : null;
    }
    case "angle": {
      const center = point(it.center);
      const from = point(it.from);
      if (!center || !from) return null;
      const sweep = it.sweep ? finiteOrNull(evalExpr(it.sweep, env)) : null;
      if (it.sweep && (sweep === null || Math.abs(sweep) > 2 * Math.PI + 1e-9)) return null;
      const to = sweep === null ? point(it.to) : sweptPoint(center, from, sweep);
      if (!to) return null;
      const value = angleBetween(center, from, to);
      return value === null ? null : { center, from, to, value: sweep ?? value, quantity: "angle", ...(sweep === null ? {} : { sweep }), ...toneOf(it.tone, env) };
    }
    case "polyline": {
      const points = pointListOrNull(evalExpr(it.points, env));
      return points && points.length >= 2 ? { points, closed: it.closed, filled: it.filled, ...toneOf(it.tone, env) } : null;
    }
    case "parts": {
      const height = it.height === undefined ? undefined : finiteOrNull(evalExpr(it.height, env));
      const parts = height === null ? null : parseBoxParts(evalExpr(it.parts, env), height);
      return parts && { parts, ...toneOf(it.tone, env) };
    }
    case "readout": {
      const rows: DisplayReadoutRow[] = [];
      for (const row of it.rows) {
        const value = valueOf(row, env);
        if (value) rows.push({ id: row.id, label: row.label, ...value, ...toneOf(row.tone, env) });
      }
      return rows.length > 0 ? { rows } : null;
    }
    case "snap": {
      const position = point(it.position);
      const snapKind = evalExpr(it.snapKind, env);
      return position && typeof snapKind === "string" && SNAP_KINDS.has(snapKind) ? { position, snapKind } : null;
    }
    default:
      return null;
  }
}

/** 🖼️ Instantiates `display.states[state]` templates using current `context`; an item with a missing operand is left out. */
export function resolveDisplay(spec: InteractionSpec, state: string, context: Record<string, unknown>, preview: SpatialPreviewKernel, model?: Model, result: LiveResult = COMPUTING_RESULT): DisplayModel {
  const resolved = model ? withResolvedInteractionPointsContext(model, context) : context;
  const env: ExprEnv = { context: resolved, result: result.value, preview, definitions: interactionDefinitions(spec) };
  const section = spec.display?.states?.find((s) => s.state === state);
  const items: DisplayItem[] = [];
  let prompted = false;
  for (const it of section?.items ?? []) {
    if (it.kind === "label" && it.role === "prompt") {
      const guard = it.when === undefined ? undefined : spec.guards?.find((row) => row.name === it.when);
      if (it.when !== undefined && !(guard && evalGuard(guard.expr, env))) continue;
      if (it.values === undefined && prompted) continue;
      prompted ||= it.values === undefined;
    }
    const params = displayParams(it, env, model, result);
    if (params === null) continue;
    items.push({ kind: it.kind, id: it.id, ...(it.role ? { role: it.role } : {}), ...(params ? { params } : {}) });
  }
  const drag = statePointerAxis(spec, state, env);
  if (drag) {
    items.unshift({ kind: "pointer-axis", id: `${state}-pointer-axis`, params: { origin: drag.origin, axis: drag.axis, revision: pointerAxisRevision(drag) } });
    if (context[POINTER_AXIS_PARALLEL_CTX] === true) {
      const text = localizedLabel("Looking along the drag axis: type the value", "Blick entlang der Zugachse: Wert eingeben");
      const at = items.findIndex((item) => item.kind === "label" && item.role === "prompt");
      const prompt: DisplayItem = { kind: "label", id: at < 0 ? `${state}-pointer-axis-prompt` : items[at]!.id, role: "prompt", params: { text, position: at < 0 ? drag.origin : items[at]!.params!.position } };
      items.splice(at < 0 ? items.length : at, at < 0 ? 0 : 1, prompt);
    }
  }
  const entry = interactionLengthEntryForState(spec, state, context);
  const lock = positiveLengthLock(context);
  const cursorRaw = readInteractionContextVec3(context, CURSOR_RAW_CTX);
  if (entry && lock != null && cursorRaw) {
    const anchor = readInteractionContextVec3(context, entry.anchor);
    if (anchor) {
      items.push({
        kind: "point",
        id: `${state}-length-cursor`,
        role: "cursor",
        params: { position: cursorRaw },
      });
      items.push({
        kind: "segment",
        id: `${state}-length-guide`,
        role: "guide",
        params: { from: anchor, to: cursorRaw },
      });
      items.push({
        kind: "dimension",
        id: `${state}-length-label`,
        role: "prompt",
        params: { from: anchor, to: cursorRaw, offset: [0, 0, 0], value: lock, quantity: "length" },
      });
    }
  }
  const scalarEntry = interactionScalarEntryForState(spec, state, context);
  if (scalarEntry?.axisAnchor) {
    const base = scalarEntryAxisBase(context, scalarEntry);
    const axis = scalarEntryAxis(scalarEntry);
    const heightLock = positiveHeightLock(context);
    const fieldVal = context[scalarEntry.field];
    const height = heightLock ?? (typeof fieldVal === "number" && Number.isFinite(fieldVal) && fieldVal > 0 ? fieldVal : null);
    if (base && height != null) {
      const raw = readInteractionContextVec3(context, CURSOR_RAW_CTX);
      const signedT = typeof context[SCALAR_AXIS_T_CTX] === "number" && Number.isFinite(context[SCALAR_AXIS_T_CTX]) ? (context[SCALAR_AXIS_T_CTX] as number) : height;
      const top = preview.scalarTopOnAxis(base, axis, height, signedT);
      items.push({
        kind: "segment",
        id: `${state}-scalar-height`,
        role: "height",
        params: { from: base, to: top },
      });
      if (raw) {
        const projected = heightLock != null ? top : preview.projectPointOnScalarAxis(base, axis, raw).projected;
        items.push({
          kind: "point",
          id: `${state}-scalar-cursor`,
          role: "cursor",
          params: { position: heightLock != null ? raw : projected },
        });
        if (heightLock != null) {
          items.push({
            kind: "segment",
            id: `${state}-scalar-guide`,
            role: "guide",
            params: { from: top, to: raw },
          });
          items.push({
            kind: "dimension",
            id: `${state}-scalar-label`,
            role: "prompt",
            params: { from: base, to: top, offset: [0, 0, 0], value: heightLock, quantity: "length" },
          });
        } else {
          items.push({
            kind: "segment",
            id: `${state}-scalar-guide`,
            role: "guide",
            params: { from: projected, to: raw },
          });
        }
      }
    }
  }
  return { items };
}

// #endregion 🖼️Display
// #endregion 📦️🎬️actions
// #region 🧪️Tests
const __actionsTestRuntime = import.meta.vitest ? await import("../🏃️runtime/🟦️.ts") : null;

if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️semio-tech-cad-js-core-box-display-committed/🟦️.ts");
  await registerTests1(import.meta.vitest, { __actionsTestRuntime, resolveDisplay }, { url: import.meta.url });
  const { registerRichnessTests } = await import("./🧪️tests/🧪️semio-tech-cad-js-interaction-richness/🟦️.ts");
  await registerRichnessTests(import.meta.vitest, { __actionsTestRuntime, resolveDisplay });
  const { registerEdgeBlendTests } = await import("./🧪️tests/🧪️semio-tech-cad-js-edge-blends/🟦️.ts");
  await registerEdgeBlendTests(import.meta.vitest, { __actionsTestRuntime, resolveDisplay });
  const { registerDragTests } = await import("./🧪️tests/🧪️semio-tech-cad-js-drags/🟦️.ts");
  await registerDragTests(import.meta.vitest, { __actionsTestRuntime, resolveDisplay });
  const { registerLiveResultTests } = await import("./🧪️tests/🧪️semio-tech-cad-js-live-results/🟦️.ts");
  await registerLiveResultTests(import.meta.vitest, { __actionsTestRuntime, resolveDisplay });
}
// #endregion 🧪️Tests
