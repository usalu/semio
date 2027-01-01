/** 🧪️ The framework ToolRun panel the plugin runtime renders for a running run (`🔌️plugin/🧫️fixtures/⏯️tool-run/
 * 🪧️panel-running.json`, pinned by the Rust `tool_run_panel_of_a_running_run_is_the_shell_fixture` law) mounts through the
 * shell's panel-tab path: a labelled run group, a real progressbar, keyboard-reachable buttons that dispatch the run's own
 * actions, and the reveal rule that opens the panel when a run starts. dom-testing-library's role queries and
 * `@testing-library/user-event` keyboard navigation are the third-party oracles. */
import { afterEach, describe, expect, it } from "vitest";
import { createElement, Fragment } from "react";
import { cleanup, render, screen } from "@semio-tech/ui-react/test";
import panelFixture from "@semio-tech/framework-plugin/testing/fixtures/tool-run/panel-running.json";
import "../../../../🐚️Shell/🟦️.tsx";
import { uiNodeToTreePanelConfig } from "../../../🌳️tree-windows/🟦️.tsx";
import { actionBindingToActionDescriptor } from "../../../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { toolRunPanelReveal, toolRunPanelTasksV1, toolRunsRevealPanelV1 } from "../../🟦️.ts";

const STYLE = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
const ACCESSIBILITY = { label: null, description: null, live: "off", shortcut: null, hidden: false };

/** 🧾️ The Rust wire omits defaulted style and accessibility fields; the shell's `BuiltNode` spells them out. */
function hostNode(node: any): any {
  return { ...node, style: { ...STYLE, ...node.style }, accessibility: { ...ACCESSIBILITY, ...node.accessibility }, menu: node.menu ?? null, children: node.children.map(hostNode) };
}

describe("⏯️ framework ToolRun panel", () => {
  afterEach(() => cleanup());

  it("renders a running run's group with its progressbar and dispatches its buttons with the run's identity", async () => {
    const dispatched: any[] = [];
    const body = hostNode(panelFixture);
    const config = uiNodeToTreePanelConfig(body, (action) => dispatched.push(action), "framework.panel.toolRun");
    render(createElement(Fragment, null, config.emptyState));
    expect(document.querySelector('[aria-label="Toy fill"]')?.getAttribute("data-ui-node-key")).toBe("framework.toolRun.1");
    expect(screen.getByRole("progressbar")).toBeTruthy();
    expect(document.querySelector('[data-ui-node-key="framework.toolRun.1.progress-value"]')?.textContent).toBe("0");
    expect(document.querySelector('[data-ui-node-key="framework.toolRun.1.progress-unit"]')?.textContent).toBe("Units:");
    const pause = screen.getByRole("button", { name: "Pause" });
    const disabled = (name: string) => { const button = screen.getByRole("button", { name }) as HTMLButtonElement; return button.disabled || button.getAttribute("aria-disabled") === "true"; };
    expect(["Pause", "Step", "Abort", "Finalize"].map(disabled)).toEqual([false, true, false, false]);
    pause.focus();
    expect(document.activeElement).toBe(pause);
    pause.click();
    screen.getByRole("button", { name: "Abort" }).click();
    const actions = dispatched.map((action) => ({ action: action.action, args: action.args }));
    expect(actions).toEqual([
      { action: "toolRunPause", args: { generation: 0, runId: "1" } },
      { action: "toolRunAbort", args: { generation: 0, runId: "1" } },
    ]);
  });

  it("reveals the panel exactly when a run it has not seen appears", () => {
    const body = hostNode(panelFixture);
    const first = toolRunPanelReveal(new Set(), body);
    expect([[...first.runs], first.added]).toEqual([[1n], [1n]]);
    const again = toolRunPanelReveal(first.runs, body);
    expect(again.added).toEqual([]);
    expect(toolRunPanelReveal(new Set(), undefined).added).toEqual([]);
  });

  it("opens the panel for runs that edit the document and leaves it alone for an app whose runs are all previews", () => {
    const tool = (mutating: boolean) => ({ run: { mutating } });
    expect([[tool(false)], [tool(false), {}], [tool(true)], [tool(false), tool(true)], [{ run: null }], undefined].map(toolRunsRevealPanelV1)).toEqual([false, false, true, true, true, true]);
  });

  it("leaves the panel alone for a run whose log is folded away into its details", () => {
    const body = hostNode(panelFixture);
    const [group] = body.children;
    const quiet = { ...body, children: [{ ...group, children: [...group.children, hostNode({ key: `${group.key}.details`, component: group.component, bindings: [], children: [] })] }] };
    const revealed = toolRunPanelReveal(new Set(), quiet);
    expect([[...revealed.runs], revealed.added]).toEqual([[1n], []]);
  });

  it("lists a live run as a Tasks-window task carrying the run's own Pause, Resume and Abort, and a terminal run as none", () => {
    const body = hostNode(panelFixture);
    const [task, ...rest] = toolRunPanelTasksV1(body);
    expect(rest).toEqual([]);
    expect({ run: task!.run, label: task!.label, status: task!.status, completed: task!.completed, total: task!.total, valueText: task!.valueText }).toEqual({ run: 1n, label: "Toy fill", status: "Running · Filling (1/1)", completed: 0, total: null, valueText: "Filling (1/1) · Units: 0" });
    expect([task!.pause?.binding.action.name, task!.pause?.disabled, task!.resume, task!.abort?.binding.action.name, task!.abort?.disabled]).toEqual(["toolRunPause", false, null, "toolRunAbort", false]);
    expect(actionBindingToActionDescriptor(task!.pause!.binding)).toEqual({ controllerId: task!.pause!.binding.action.scope, action: "toolRunPause", args: { generation: 0, runId: "1" } });
    const retarget = (node: any, from: string, to: string): any => ({ ...node, key: node.key.replace(from, to), bindings: node.bindings.map((binding: any) => ({ ...binding, action: { ...binding.action, name: binding.action.name === from ? to : binding.action.name } })), children: node.children.map((child: any) => retarget(child, from, to)) });
    const [paused] = toolRunPanelTasksV1(retarget(body, "toolRunPause", "toolRunResume"));
    expect([paused!.pause, paused!.resume?.binding.action.name]).toEqual([null, "toolRunResume"]);
    const strip = (node: any): any => ({ ...node, children: node.key.endsWith(".actions") ? [] : node.children.map(strip) });
    expect(toolRunPanelTasksV1(strip(body))).toEqual([]);
    expect(toolRunPanelTasksV1(undefined)).toEqual([]);
  });
});
