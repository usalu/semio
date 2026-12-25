// #region 🧲️Header
/** 🪟️ The window a tool run start addresses. The guest admits read-only runs per tool and window
 * ({@link ToolRunDefinition}), so every start of one program's tool goes to one window, whichever window asks.
 * Pause, step and abort need no window: they name the run. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import type { ToolRunDefinition } from "@semio-tech/framework";
// #endregion 🔌️Adapters

//#region 🪟️ToolRunWindow
const HELD = new WeakMap<object, Map<string, Map<string, string>>>();

/** 🗃️ The `held` windows of one program instance, shared by the input funnel and the program's own effects. */
export function toolRunWindowsOfV1(plugin: object, instanceId: unknown): Map<string, string> {
  const instances = HELD.get(plugin) ?? new Map<string, Map<string, string>>();
  HELD.set(plugin, instances);
  const held = instances.get(String(instanceId)) ?? new Map<string, string>();
  instances.set(String(instanceId), held);
  return held;
}

/** 🛠️ The tools and utilities of an app definition, as far as they declare runs. */
export interface ToolRunAppV1 {
  readonly tools?: readonly { readonly id: string; readonly run?: Pick<ToolRunDefinition, "mutating" | "windows"> }[];
  readonly utilities?: readonly { readonly id: string; readonly run?: Pick<ToolRunDefinition, "mutating" | "windows"> }[];
}

export interface ToolRunStartV1 {
  readonly app: ToolRunAppV1;
  readonly toolId?: unknown;
  readonly activeUtilityId?: string | null;
  readonly activeToolId?: string | null;
  /** 🪟️ The open window instances, in view order. */
  readonly windows: readonly { readonly id: string; readonly windowKindId: string }[];
  /** 🎯️ The window the input came from. */
  readonly requested: string | undefined;
  /** 🏃️ Per tool id, the window the program's last start of it went to. */
  readonly held: Map<string, string>;
  /** 🙋️ The program named the requested window itself: one of the first declared kind is taken as it is. */
  readonly chosen?: boolean;
}

/** 🎯️ The window instance a start addresses, remembered in `held`: a program's own choice of the first declared kind,
 * else the one the tool's last start went to while it is open, else the requested window if it is of the first declared window kind that is open, else the first open instance
 * of that kind. A mutating run, an undeclared tool or no open declared kind keeps the requested window. */
export function toolRunStartWindowV1({ app, toolId, activeUtilityId, activeToolId, windows, requested, held, chosen }: ToolRunStartV1): string | undefined {
  const declared = [...(app.tools ?? []), ...(app.utilities ?? [])].filter((entry) => entry.run);
  const active = [activeUtilityId, activeToolId].find((id) => declared.some((entry) => entry.id === id));
  const id = typeof toolId === "string" ? toolId : (active ?? (declared.length === 1 ? declared[0]!.id : activeToolId));
  const run = declared.find((entry) => entry.id === id)?.run;
  if (!id || !run || run.mutating) return requested;
  const kept = windows.find((window) => window.id === held.get(id));
  const open = (run.windows ?? []).map((kind) => windows.filter((window) => window.windowKindId === kind)).find((instances) => instances.length > 0);
  const own = chosen && windows.some((window) => window.id === requested && window.windowKindId === run.windows?.[0]) ? requested : undefined;
  const target = own ?? kept?.id ?? (open ? (open.find((window) => window.id === requested) ?? open[0]!).id : requested);
  if (target !== undefined) held.set(id, target);
  return target;
}
//#endregion 🪟️ToolRunWindow
