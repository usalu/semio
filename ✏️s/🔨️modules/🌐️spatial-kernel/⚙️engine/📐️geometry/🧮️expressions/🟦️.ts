/** 🧮️ The interaction expression language: `Expr` nodes, environments, evaluation, guards, path targets on an environment and entity property reads. */
import { ephemeralWeakMap } from "@semio-tech/framework";
import type { Vec3 } from "@semio-tech/framework-3d-js";
import type { SpatialKernel, SpatialPreviewKernel } from "../../🗺️spatial/🟦️.ts";
import { type PathRoot, type PathSegment, type PathTarget, readPathSegments, writePathSegments, clearPathSegments, AttributeTable, type ModelEntityRef } from "../🗺️paths/🟦️.ts";
import { Model } from "../🧊️model/🟦️.ts";
import type { ModelEntityKind } from "../🟦️.ts";
import { EXPR_FUNCTION_NAMES, callExprFunction, finiteOrNull, totalValue, vec3OrNull } from "./🧰️functions/🟦️.ts";

export { EXPR_FUNCTION_NAMES, callExprFunction, finiteOrNull, openingsOverlap, planarArea, pointListOrNull, polygonDefect, polygonMeasures, segmentParameter, vec3OrNull, type ExprFunctionName, type Opening } from "./🧰️functions/🟦️.ts";

//#region 🗺️Paths
function pathRootRecord(root: PathRoot, env: ExprEnv): unknown {
  if (root === "context") return env.context;
  if (root === "params") return env.params ?? {};
  if (root === "result") return env.result;
  return env.event;
}

/** 🧭️ Resolves a `PathTarget` against `ExprEnv`. */
export function readPathTarget(t: PathTarget, env: ExprEnv): unknown {
  return readPathSegments(pathRootRecord(t.root, env), t.segments);
}

/** 🧭️ Writes into `env.context` using a context-rooted path. */
export function writePathTarget(t: PathTarget, env: ExprEnv, value: unknown): void {
  if (t.root !== "context") return;
  writePathSegments(env.context, t.segments, value);
}

/** 🧭️ Clears `target` on `env.context`. */
export function clearPathTarget(t: PathTarget, env: ExprEnv): void {
  if (t.root !== "context") return;
  clearPathSegments(env.context, t.segments);
}
// #endregion 🗺️Paths

// #region 🗺️Expr
/** 🗺️ Tagged declarative expression evaluated by `evalExpr`. */
export type Expr = ExprPath | ExprConst | ExprVar | ExprField | ExprLet | ExprExists | ExprNotEmpty | ExprAll | ExprAny | ExprNot | ExprAbs | ExprDistance | ExprKernelCall | ExprBinop | ExprFold | ExprVector | ExprIf | ExprList | ExprObject | ExprSequence | ExprCall | ExprDefinitionReference;

/** 📎️ The value of a named definition of the document. */
export interface ExprDefinitionReference {
  readonly kind: "definition";
  readonly name: string;
}

/** 📎️ One entry of the top-level `definitions` list; its value sees `context`, `event` and the entries before it. */
export interface ExprDefinition {
  readonly name: string;
  readonly value: Expr;
}

export interface ExprPath {
  readonly kind: "path";
  readonly root: PathRoot;
  readonly segments: readonly PathSegment[];
}

export interface ExprConst {
  readonly kind: "const";
  readonly value: unknown;
}

export interface ExprVar {
  readonly kind: "var";
  readonly name: string;
}

export interface ExprField {
  readonly kind: "field";
  readonly object: Expr;
  readonly name: string;
}

export interface ExprLet {
  readonly kind: "let";
  readonly bindings: readonly { readonly name: string; readonly value: Expr }[];
  readonly in: Expr;
}

export interface ExprExists {
  readonly kind: "exists";
  readonly target: PathTarget;
}

export interface ExprNotEmpty {
  readonly kind: "notEmpty";
  readonly target: PathTarget;
}

export interface ExprAll {
  readonly kind: "all";
  readonly args: readonly Expr[];
}

export interface ExprAny {
  readonly kind: "any";
  readonly args: readonly Expr[];
}

export interface ExprNot {
  readonly kind: "not";
  readonly arg: Expr;
}

export interface ExprAbs {
  readonly kind: "abs";
  readonly arg: Expr;
}

export interface ExprDistance {
  readonly kind: "distance";
  readonly a: Expr;
  readonly b: Expr;
}

export interface ExprKernelCall {
  readonly kind: "kernel.call";
  readonly function: string;
  readonly args?: Record<string, Expr>;
}

export interface ExprBinop {
  readonly kind: "binop";
  readonly operation: "==" | "!=" | ">" | "<" | ">=" | "<=" | "+" | "-" | "*" | "/";
  readonly left: Expr;
  readonly right: Expr;
}

export interface ExprFold {
  readonly kind: "fold";
  readonly operation: "min" | "max";
  readonly args: readonly [Expr, Expr];
}

export interface ExprVector {
  readonly kind: "vector";
  readonly x: Expr;
  readonly y: Expr;
  readonly z: Expr;
}

export interface ExprIf {
  readonly kind: "if";
  readonly condition: Expr;
  readonly then: Expr;
  readonly else: Expr;
}

export interface ExprList {
  readonly kind: "list";
  readonly items: readonly Expr[];
}

export interface ExprObject {
  readonly kind: "object";
  readonly fields: Readonly<Record<string, Expr>>;
}

export interface ExprSequence {
  readonly kind: "sequence";
  readonly count: Expr;
  readonly index: string;
  readonly item: Expr;
}

export interface ExprCall {
  readonly kind: "call";
  readonly function: string;
  readonly args: readonly Expr[];
}

/** 🔢️ Largest number of items a `sequence` yields. */
export const EXPR_SEQUENCE_LIMIT = 256;

export interface ExprEnv {
  readonly context: Record<string, unknown>;
  readonly event?: Record<string, unknown>;
  readonly params?: Record<string, unknown>;
  readonly result?: unknown;
  readonly vars?: Record<string, unknown>;
  readonly model?: Model;
  readonly metadata?: AttributeTable;
  readonly activeModelDefinitionId?: string | null;
  readonly kernel?: SpatialKernel;
  readonly actionId?: string;
  readonly preview?: SpatialPreviewKernel;
  readonly definitions?: ReadonlyMap<string, Expr>;
  readonly pass?: ExprEnv;
}

function envWithVars(base: ExprEnv, vars: Record<string, unknown>): ExprEnv {
  return { ...base, vars: { ...base.vars, ...vars }, pass: base.pass ?? base };
}

/** ⚖️ Truthiness shared by guards, `if`, `all`, `any` and `not`: empty text, lists and records are false. */
export function truthy(value: unknown): boolean {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return Boolean(value);
}

function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (!a || !b || typeof a !== "object" || typeof b !== "object" || Array.isArray(a) !== Array.isArray(b)) return false;
  const keys = Object.keys(a);
  return keys.length === Object.keys(b).length && keys.every((key) => key in b && sameValue((a as Record<string, unknown>)[key], (b as Record<string, unknown>)[key]));
}

function isModelEntityRef(v: unknown): v is ModelEntityRef {
  if (!v || typeof v !== "object") return false;
  const o = v as Record<string, unknown>;
  return typeof o.kind === "string" && typeof o.id === "string";
}

/** 🧭️ Reads `name` from metadata, geometry records, or model objects. */
export function readModelEntityProperty(
  model: Model,
  meta: AttributeTable | undefined,
  kind: ModelEntityKind,
  id: string,
  name: string,
  opts?: {
    readonly activeModelDefinitionId?: string | null;
    readonly preview?: SpatialPreviewKernel;
  },
): unknown {
  const bag = meta?.get(id);
  if (bag && name in bag) return (bag as Record<string, unknown>)[name];
  switch (kind) {
    case "anchor": {
      const anchor = model.anchors[id];
      if (!anchor) return undefined;
      if (name === "position") return opts?.preview?.evaluateAnchorPosition(model, anchor) ?? anchor.position;
      return (anchor as unknown as Record<string, unknown>)[name];
    }
    case "vertex":
      return (model.vertices[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "edge":
      return (model.edges[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "wire":
      return (model.wires[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "face":
      return (model.faces[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "shell":
      return (model.shells[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "solid":
      return (model.solids[id] as unknown as Record<string, unknown> | undefined)?.[name];
    case "object": {
      const hit = model.objects[id];
      if (!hit) return undefined;
      if (name === "id") return id;
      if (name === "typology") return hit.typology;
      if (name === "primitives") return hit.primitives;
      return (hit.attributes as Record<string, unknown> | undefined)?.[name];
    }
    case "geometry":
      return model.solids[id] ? id : undefined;
    case "attribute":
      return meta?.get(id)?.[name];
    default:
      return undefined;
  }
}

function arithmetic(operation: "+" | "-" | "*" | "/", left: number, right: number): number | null {
  const value = operation === "+" ? left + right : operation === "-" ? left - right : operation === "*" ? left * right : left / right;
  return finiteOrNull(value);
}

const PASS_VALUES = ephemeralWeakMap<ExprEnv, Map<string, unknown>>("s.spatial-kernel.geometry.EXPR_PASS_VALUES");

function definitionValue(name: string, env: ExprEnv): unknown {
  const pass = env.pass ?? env;
  let values = PASS_VALUES.get(pass);
  if (!values) PASS_VALUES.set(pass, (values = new Map()));
  if (values.has(name)) return values.get(name);
  const expr = pass.definitions?.get(name);
  const value = expr ? totalValue(evalExpr(expr, { ...pass, vars: undefined, pass })) : null;
  values.set(name, value);
  return value;
}

/** 🧮️ Evaluates a tagged `Expr` against `ExprEnv` (guards + action values). One environment object is one pass: a definition is evaluated at most once in it, so build a new one after `context` or `event` changed. */
export function evalExpr(expr: Expr, env: ExprEnv): unknown {
  switch (expr.kind) {
    case "const":
      return expr.value;
    case "path":
      return readPathTarget({ root: expr.root, segments: expr.segments }, env);
    case "var":
      return env.vars ? env.vars[expr.name] : undefined;
    case "definition":
      return definitionValue(expr.name, env);
    case "field": {
      const o = evalExpr(expr.object, env);
      const model = env.model;
      if (model && isModelEntityRef(o)) {
        return readModelEntityProperty(model, env.metadata, o.kind, o.id, expr.name, {
          activeModelDefinitionId: env.activeModelDefinitionId,
          preview: env.preview,
        });
      }
      if (o !== null && o !== undefined && typeof o === "object" && !Array.isArray(o)) {
        return (o as Record<string, unknown>)[expr.name];
      }
      return undefined;
    }
    case "let": {
      let scope = env;
      for (const b of expr.bindings) scope = envWithVars(scope, { [b.name]: evalExpr(b.value, scope) });
      return evalExpr(expr.in, scope);
    }
    case "exists": {
      const v = readPathTarget(expr.target, env);
      return v !== undefined && v !== null;
    }
    case "notEmpty": {
      const v = readPathTarget(expr.target, env);
      if (v === undefined || v === null) return false;
      if (Array.isArray(v)) return v.length > 0;
      if (typeof v === "string") return v.length > 0;
      return true;
    }
    case "all":
      return expr.args.every((x) => truthy(evalExpr(x, env)));
    case "any":
      return expr.args.some((x) => truthy(evalExpr(x, env)));
    case "not":
      return !truthy(evalExpr(expr.arg, env));
    case "abs": {
      const v = finiteOrNull(evalExpr(expr.arg, env));
      return v === null ? null : Math.abs(v);
    }
    case "distance":
      return callExprFunction("distance", [evalExpr(expr.a, env), evalExpr(expr.b, env)]);
    case "fold":
      return callExprFunction(expr.operation, [evalExpr(expr.args[0], env), evalExpr(expr.args[1], env)]);
    case "vector":
      return vec3OrNull([evalExpr(expr.x, env), evalExpr(expr.y, env), evalExpr(expr.z, env)]);
    case "if":
      return evalExpr(truthy(evalExpr(expr.condition, env)) ? expr.then : expr.else, env) ?? null;
    case "list":
      return expr.items.map((item) => totalValue(evalExpr(item, env)));
    case "object":
      return Object.fromEntries(Object.entries(expr.fields).map(([name, field]) => [name, totalValue(evalExpr(field, env))]));
    case "sequence": {
      const count = finiteOrNull(evalExpr(expr.count, env));
      if (count === null) return null;
      const size = Math.min(EXPR_SEQUENCE_LIMIT, Math.max(0, Math.floor(count)));
      return Array.from({ length: size }, (_, i) => totalValue(evalExpr(expr.item, envWithVars(env, { [expr.index]: i }))));
    }
    case "call":
      return callExprFunction(
        expr.function,
        expr.args.map((arg) => evalExpr(arg, env)),
      );
    case "binop": {
      const left = evalExpr(expr.left, env);
      const right = evalExpr(expr.right, env);
      switch (expr.operation) {
        case "==":
          return sameValue(left, right);
        case "!=":
          return !sameValue(left, right);
        case ">":
          return typeof left === "number" && typeof right === "number" && left > right;
        case "<":
          return typeof left === "number" && typeof right === "number" && left < right;
        case ">=":
          return typeof left === "number" && typeof right === "number" && left >= right;
        case "<=":
          return typeof left === "number" && typeof right === "number" && left <= right;
        case "+":
        case "-":
        case "*":
        case "/":
          return typeof left === "number" && typeof right === "number" ? arithmetic(expr.operation, left, right) : null;
        default:
          return undefined;
      }
    }
    default:
      return undefined;
  }
}

/** 🧭️ Coerces `evalExpr` output to strict boolean guard result. */
export function evalGuard(expr: Expr, env: ExprEnv): boolean {
  return truthy(evalExpr(expr, env));
}
// #endregion 🗺️Expr

// #region 🧾️Admission
const EXPR_CHILDREN: Readonly<Record<Expr["kind"], readonly string[]>> = {
  path: [], const: [], var: [], definition: [], exists: [], notEmpty: [],
  field: ["object"], let: ["in"], all: [], any: [], not: ["arg"], abs: ["arg"], distance: ["a", "b"], "kernel.call": [], binop: ["left", "right"], fold: [],
  vector: ["x", "y", "z"], if: ["condition", "then", "else"], list: [], object: [], sequence: ["count", "item"], call: [],
};

const BINOPS = new Set(["==", "!=", ">", "<", ">=", "<=", "+", "-", "*", "/"]);

const NO_DEFINITIONS: ReadonlySet<string> = new Set();

/** 🧾️ Whether `raw` is a complete expression tree of known kinds, operators, functions and `definitions` names; an unknown one is refused, never evaluated to `null`. */
export function isExpr(raw: unknown, definitions: ReadonlySet<string> = NO_DEFINITIONS): raw is Expr {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return false;
  const node = raw as Record<string, unknown>;
  const kind = node.kind;
  if (typeof kind !== "string" || !Object.prototype.hasOwnProperty.call(EXPR_CHILDREN, kind)) return false;
  if (!EXPR_CHILDREN[kind as Expr["kind"]].every((name) => isExpr(node[name], definitions))) return false;
  const every = (value: unknown): boolean => Array.isArray(value) && value.every((item) => isExpr(item, definitions));
  const record = (value: unknown): boolean => Boolean(value) && typeof value === "object" && !Array.isArray(value) && Object.values(value as object).every((item) => isExpr(item, definitions));
  switch (kind as Expr["kind"]) {
    case "definition":
      return definitions.has(String(node.name));
    case "binop":
      return BINOPS.has(String(node.operation));
    case "fold":
      return (node.operation === "min" || node.operation === "max") && every(node.args);
    case "all":
    case "any":
      return every(node.args);
    case "list":
      return every(node.items);
    case "object":
      return record(node.fields);
    case "sequence":
      return typeof node.index === "string" && node.index.length > 0;
    case "call":
      return (EXPR_FUNCTION_NAMES as readonly string[]).includes(String(node.function)) && every(node.args);
    case "let":
      return Array.isArray(node.bindings) && node.bindings.every((b) => Boolean(b) && typeof (b as { name?: unknown }).name === "string" && isExpr((b as { value?: unknown }).value, definitions));
    case "kernel.call":
      return typeof node.function === "string" && (node.args === undefined || record(node.args));
    default:
      return true;
  }
}
// #endregion 🧾️Admission
