// #region 🧲️Header
/** ⏯️ The shell side of the framework ToolRun panel (`framework.panel.toolRun`, body `framework.body.toolRun`):
 * which runs a rendered panel body holds, whether a run the shell has not seen yet started — the moment the shell
 * reveals the panel — and each live run as the Tasks window lists it. The group-key law is `⏯️tool-run`'s own
 * (`toolRunPanelNewRuns`), pinned by its lifecycle fixture; the wgpu Shell reads the same law in Rust. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import type { ActionBinding, BuiltNode } from "@semio-tech/framework";
import { TOOL_RUN_ABORT_ACTION_ID, TOOL_RUN_PAUSE_ACTION_ID, TOOL_RUN_RESUME_ACTION_ID, toolRunPanelGroupRun, toolRunPanelNewRuns } from "@semio-tech/framework/tool-run";
// #endregion 🔌️Adapters

//#region ⏯️ToolRunPanel
/** 📣️ The runs the rendered ToolRun panel `body` holds, and the ones of them not in `seen` — a non-empty `added` asks the
 * shell to reveal the panel. A run whose log is folded away (`<group>.details`) is followed in its tool's own windows and
 * never asks for the panel. A panel that has not rendered yet holds no runs. */
export function toolRunPanelReveal(seen: ReadonlySet<bigint>, body: BuiltNode | undefined): { readonly runs: ReadonlySet<bigint>; readonly added: readonly bigint[] } {
  const { current, added } = toolRunPanelNewRuns(seen, (body?.children ?? []).map((group) => group.key));
  const quiet = new Set((body?.children ?? []).filter((group) => toolRunPanelNode(group, `${group.key}.details`)).map((group) => toolRunPanelGroupRun(group.key)));
  return { runs: current, added: added.filter((run) => !quiet.has(run)) };
}

/** 🤫️ Whether a started run of these tools opens the panel. A run that edits nothing is a live preview: the windows it names already show its state, so an app with only such runs keeps the user's panels as they are. */
export function toolRunsRevealPanelV1(tools: readonly { readonly run?: { readonly mutating: boolean } | null }[] | undefined): boolean {
  const runs = (tools ?? []).flatMap((tool) => (tool.run ? [tool.run] : []));
  return runs.length === 0 || runs.some((run) => run.mutating);
}

/** ⏯️ One of a run's own panel controls, re-offered elsewhere: the binding its button fires and whether the run's state
 * allows it right now. */
export interface ToolRunPanelControlV1 {
  readonly binding: ActionBinding;
  readonly disabled: boolean;
}

/** ⏯️ One LIVE run of a ToolRun panel body — running or paused, never a terminal one — as the Tasks window lists it: the
 * tool's label, the run's status line, its progress and the run's own Pause / Resume / Abort controls (`null` when the
 * panel does not offer that verb in the run's state). */
export interface ToolRunPanelTaskV1 {
  readonly run: bigint;
  readonly label: string;
  readonly status: string;
  readonly completed: number;
  readonly total: number | null;
  readonly valueText: string;
  readonly pause: ToolRunPanelControlV1 | null;
  readonly resume: ToolRunPanelControlV1 | null;
  readonly abort: ToolRunPanelControlV1 | null;
}

function toolRunPanelNode(group: BuiltNode, key: string): BuiltNode | undefined {
  const pending = [...group.children];
  for (let node = pending.shift(); node; node = pending.shift()) {
    if (node.key === key) return node;
    pending.push(...node.children);
  }
  return undefined;
}

/** 🏁️ Terminal panel identities newly observed since the previous rendered body. */
export function toolRunPanelTerminalV1(previous: ReadonlySet<bigint>, body: BuiltNode): { readonly terminal: ReadonlySet<bigint>; readonly refresh: boolean } {
  const terminal = new Set<bigint>();
  for (const group of body.children) {
    const run = toolRunPanelGroupRun(group.key);
    if (run !== null && toolRunPanelNode(group, `${group.key}.toolRunDismiss`)) terminal.add(run);
  }
  return { terminal, refresh: [...terminal].some((run) => !previous.has(run)) };
}

function toolRunPanelControl(group: BuiltNode, action: string): ToolRunPanelControlV1 | null {
  const button = toolRunPanelNode(group, `${group.key}.${action}`);
  const binding = button?.bindings.find((candidate) => candidate.trigger === "activate");
  return button && binding ? { binding, disabled: button.disabled } : null;
}

/** 🏃️ The live runs a rendered ToolRun panel `body` holds, oldest first, read from the SAME body the ToolRun panel
 * renders — the run's own status, progress and controls — so the Tasks window can only ever offer what the run's owner
 * offers. A run whose panel group offers neither Pause nor Resume is terminal (Start/Dismiss only) and is not a task. */
export function toolRunPanelTasksV1(body: BuiltNode | undefined): readonly ToolRunPanelTaskV1[] {
  return (body?.children ?? []).flatMap((group): ToolRunPanelTaskV1[] => {
    const run = toolRunPanelGroupRun(group.key);
    if (run === null) return [];
    const pause = toolRunPanelControl(group, TOOL_RUN_PAUSE_ACTION_ID);
    const resume = toolRunPanelControl(group, TOOL_RUN_RESUME_ACTION_ID);
    if (pause === null && resume === null) return [];
    const status = toolRunPanelNode(group, `${group.key}.status`);
    const progress = toolRunPanelNode(group, `${group.key}.progress`);
    const label = group.accessibility.label ?? "";
    return [{
      run,
      label,
      status: status?.component.type === "text" ? status.component.value : "",
      completed: progress?.component.type === "progress" ? progress.component.completed : 0,
      total: progress?.component.type === "progress" ? (progress.component.total ?? null) : null,
      valueText: progress?.component.type === "progress" ? progress.component.valueText : "",
      pause,
      resume,
      abort: toolRunPanelControl(group, TOOL_RUN_ABORT_ACTION_ID),
    }];
  });
}
//#endregion ⏯️ToolRunPanel
