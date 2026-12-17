/** 🌳️ Resolve one stable visible-tree interval without mutating selection. */
export type RangeRow = Readonly<{path: string; parent: string | null; order: number; target: string | null; defaultOpen?: boolean}>;
export type RangeRefusal = "stale-revision" | "cancelled" | "invalid-tree" | "row-limit" | "target-limit" | "identity-limit" | "missing-endpoint";
export type RangeResult = Readonly<{ok: true; targets: readonly string[]; anchor: string}> | Readonly<{ok: false; reason: RangeRefusal}>;
export type RangeRequest = Readonly<{
  revision: string;
  sourceRevision: string;
  anchor: string;
  target: string;
  open: Readonly<Record<string, boolean>>;
  rows: Iterable<RangeRow>;
  limits: Readonly<{rows: number; targets: number; identityUnits: number}>;
  current: () => boolean;
  cancelled: () => boolean;
}>;

type Frame = { path: string | null; visible: boolean; open: boolean; lastOrder: number };
const refusal = (reason: RangeRefusal): RangeResult => ({ok: false, reason});

/** 🔎️ Rows must arrive in parent-before-child preorder with strictly increasing sibling ordinals. */
export function resolveVisibleTreeRange(request: RangeRequest): RangeResult {
  const {revision, sourceRevision, anchor, target, limits} = request;
  if (revision !== sourceRevision || !request.current()) return refusal("stale-revision");
  if (request.cancelled()) return refusal("cancelled");
  if (![limits.rows, limits.targets, limits.identityUnits].every(value => Number.isSafeInteger(value) && value >= 0)) return refusal("invalid-tree");
  const stack: Frame[] = [{path: null, visible: true, open: true, lastOrder: -1}];
  const seen = new Set<string>();
  const targets: string[] = [];
  let count = 0, units = 0, endpoints = 0, collecting = false;
  for (const row of request.rows) {
    if (request.cancelled()) return refusal("cancelled");
    if (!request.current()) return refusal("stale-revision");
    if (++count > limits.rows) return refusal("row-limit");
    if (typeof row.path !== "string" || row.path.length === 0 || (row.parent !== null && (typeof row.parent !== "string" || row.parent.length === 0)) || !Number.isSafeInteger(row.order) || row.order < 0 || (row.target !== null && (typeof row.target !== "string" || row.target.length === 0)) || (row.defaultOpen !== undefined && typeof row.defaultOpen !== "boolean") || seen.has(row.path)) return refusal("invalid-tree");
    units += row.path.length + (row.parent?.length ?? 0) + (row.target?.length ?? 0);
    if (units > limits.identityUnits) return refusal("identity-limit");
    while (stack.length > 1 && stack[stack.length - 1]!.path !== row.parent) stack.pop();
    const parent = stack[stack.length - 1]!;
    if (parent.path !== row.parent || row.order <= parent.lastOrder) return refusal("invalid-tree");
    parent.lastOrder = row.order;
    seen.add(row.path);
    const visible = parent.visible && parent.open;
    if (visible && row.target !== null) {
      const endpoint = row.path === anchor || row.path === target;
      if (endpoint && endpoints === 0) collecting = true;
      if (collecting) {
        if (targets.length >= limits.targets) return refusal("target-limit");
        targets.push(row.target);
      }
      if (endpoint) {
        endpoints += anchor === target ? 2 : 1;
        if (endpoints === 2) collecting = false;
      }
    }
    const override = Object.hasOwn(request.open, row.path) ? request.open[row.path] : undefined;
    if (override !== undefined && typeof override !== "boolean") return refusal("invalid-tree");
    stack.push({path: row.path, visible, open: override ?? row.defaultOpen ?? false, lastOrder: -1});
  }
  if (request.cancelled()) return refusal("cancelled");
  if (!request.current()) return refusal("stale-revision");
  if (endpoints !== 2) return refusal("missing-endpoint");
  return {ok: true, targets, anchor};
}
