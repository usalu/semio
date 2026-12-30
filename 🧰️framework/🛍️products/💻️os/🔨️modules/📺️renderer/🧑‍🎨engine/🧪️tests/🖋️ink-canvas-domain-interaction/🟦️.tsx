/** 🖋️ Mounted React oracle for InkCanvas's canonical interaction-domain wire contract. */
import fixture from "../🧫️fixtures/🖋️ink-canvas-domain-interaction/🔣️.json";
import Ajv from "ajv";
import { act, createElement, type ContextType } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { InkCanvasHost } from "../../🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createVersionedRegisterV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { inputBarrierForRootV1 } from "../../🧱️elements/🚦️input-order/🟦️.ts";
import { windowInputReadersV1 } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { beginActiveInput, WindowActiveUtilityContext } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

function mountHost(activeUtility = "selectDirect", interactive = true, viewMode = "composite", selectionJson = fixture.scene.selectionJson, register: ContextType<typeof WindowActiveUtilityContext> = null, document = fixture.document) {
  const actions: any[] = [];
  const node = {
    type: "componentScene",
    surfaceId: fixture.scene.surfaceId,
    controllerId: fixture.scene.controllerId,
    componentKind: "ink-canvas",
    inkCanvas: {
      documentJson: JSON.stringify(document),
      selectionJson,
      hoveredId: fixture.scene.hoveredId,
      activeUtility,
      viewMode,
      interactive,
      interactionDomain: fixture.scene.interactionDomain,
    },
  };
  const mounted = render(createElement(WindowActiveUtilityContext.Provider, { value: register }, createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any)));
  const root = mounted.container.querySelector(`[data-surface-id="${fixture.scene.surfaceId}"]`) as HTMLDivElement;
  Object.defineProperty(root, "getBoundingClientRect", {
    value: () => ({ x: 0, y: 0, left: 0, top: 0, right: fixture.viewport.width, bottom: fixture.viewport.height, width: fixture.viewport.width, height: fixture.viewport.height, toJSON: () => ({}) }),
  });
  return { actions, mounted, root };
}

function expectedAction(testCase: any): any {
  return {
    controllerId: fixture.scene.controllerId,
    action: testCase.action,
    args: { surfaceId: fixture.scene.surfaceId, ...testCase.args },
  };
}

function caseById(id: string): any {
  return fixture.cases.find((entry: any) => entry.id === id);
}

afterEach(() => cleanup());

describe("InkCanvas canonical interaction domain", () => {
  it("cancels scrolling only on the canvas and dispatches its anchored zoom", () => {
    const canvas = mountHost();
    const wheel = new WheelEvent("wheel", fixture.wheel.event);
    act(() => { canvas.root.dispatchEvent(wheel); });
    expect(wheel.defaultPrevented).toBe(true);
    expect(canvas.actions).toHaveLength(1);
    const { action, args, controllerId } = canvas.actions[0];
    expect(action).toBe(fixture.wheel.action);
    expect(controllerId).toBe(fixture.scene.controllerId);
    expect(args.surfaceId).toBe(fixture.scene.surfaceId);
    for (const coordinate of ["x", "y", "zoom"] as const) expect(args.camera[coordinate]).toBeCloseTo(fixture.wheel.camera[coordinate]);
    const navigator = mountHost("selectDirect", false, "navigator");
    const navigatorWheel = new WheelEvent("wheel", fixture.wheel.event);
    act(() => { navigator.root.dispatchEvent(navigatorWheel); });
    expect(navigatorWheel.defaultPrevented).toBe(false);
    expect(navigator.actions).toEqual([]);
  });

  it("validates the neutral cross-renderer contract and forbids removed app-private selection verbs", () => {
    expect(fixture.identity).toEqual({ requiresInteractionId: true, missingInteractionId: "refuse-target", rawIdFallback: false, incomingPaintIds: "raw" });
    expect(fixture.forbiddenActions).toEqual(["setHover", "setSelection"]);
    const validateDomain = new Ajv().compile(fixture.interactionDomainSchema);
    expect(validateDomain(fixture.scene.interactionDomain)).toBe(true);
    for (const invalid of fixture.invalidInteractionDomains) {
      expect(validateDomain(invalid)).toBe(false);
    }
  });

  it("publishes canonical topology hover and an exact empty hover clear", () => {
    const { actions, root } = mountHost();
    for (const id of ["pointer-hover", "pointer-background"]) {
      const testCase = caseById(id);
      fireEvent.pointerMove(root, { clientX: testCase.gesture.x, clientY: testCase.gesture.y, pointerId: 7 });
      expect(actions.at(-1)).toEqual(expectedAction(testCase));
    }
    expect(actions.every((entry) => !fixture.forbiddenActions.includes(entry.action))).toBe(true);
  });

  it("clears the pointer hover when the pointer leaves directly from a block", () => {
    const { actions, root } = mountHost();
    const hover = caseById("pointer-hover");
    fireEvent.pointerMove(root, { clientX: hover.gesture.x, clientY: hover.gesture.y, pointerId: 7 });
    fireEvent.pointerLeave(root, { pointerId: 7 });
    expect(actions).toEqual([expectedAction(hover), expectedAction(caseById("pointer-leave"))]);
  });

  it("publishes only changes of the pointer hover target", () => {
    const { actions, root } = mountHost();
    for (const id of fixture.hoverSequence.inputs) {
      const { gesture } = caseById(id);
      if (id === "pointer-leave") fireEvent.pointerLeave(root, { pointerId: 7 });
      else fireEvent.pointerMove(root, { clientX: gesture.x, clientY: gesture.y, pointerId: 7 });
    }
    expect(actions).toEqual(fixture.hoverSequence.published.map((id: string) => expectedAction(caseById(id))));
  });

  it("does not publish pointer hover from a read-only scene", () => {
    const { actions, root } = mountHost("selectDirect", false);
    fireEvent.pointerLeave(root, { pointerId: 7 });
    expect(actions).toEqual([]);
  });

  it("publishes replace, additive and empty picks through interactionSelect", () => {
    for (const id of ["replace-pick", "additive-pick", "background-clear"]) {
      const { actions, root } = mountHost();
      const testCase = caseById(id);
      const target = testCase.gesture.blockId ? root.querySelector(`[data-ink-block-id="${testCase.gesture.blockId}"]`) : root;
      expect(target).not.toBeNull();
      fireEvent.pointerDown(target!, { button: 0, pointerId: 11, shiftKey: testCase.gesture.shiftKey, clientX: testCase.gesture.x ?? 40, clientY: testCase.gesture.y ?? 40 });
      expect(actions.at(-1)).toEqual(expectedAction(testCase));
      cleanup();
    }
  });

  it.each(fixture.liveUtility)("$id resolves input ownership at pointer time", ({ rendered, chosen, renderedTool, chosenTool, foreign, button, action }) => {
    const cell = createVersionedRegisterV1<string | null>(rendered);
    const tool = createVersionedRegisterV1<string | null>(renderedTool);
    const readers = windowInputReadersV1(cell, tool);
    const register = { surfaceId: foreign ? "other" : fixture.scene.surfaceId, utilityId: rendered, read: readers.readWindowUtility, readTool: readers.readTool };
    const { actions, root } = mountHost(rendered ?? "selectDirect", true, "composite", "[]", register, { ...fixture.document, blocks: [] });
    cell.write(chosen, null);
    tool.write(chosenTool, null);
    fireEvent.pointerDown(root, { button: button ?? 0, pointerId: 19, clientX: 80, clientY: 100 });
    expect(actions.at(-1)?.action ?? null).toBe(action);
  });

  it.each(fixture.settlements)("keeps a sibling responsive when its utility takes precedence while the shared tool resolves as $kind on $release", async ({ kind, release, phases: expected }) => {
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    const barrier = inputBarrierForRootV1(scope.rootRef);
    const cell = createVersionedRegisterV1<string | null>(null);
    const sibling = createVersionedRegisterV1<string | null>("selectDirect");
    const sharedTool = createVersionedRegisterV1<string | null>(null);
    const actions: string[][] = [[], []];
    const phases: string[] = [];
    const committed: unknown[] = [];
    const pane = (value: typeof cell, index: number) => {
      const readers = windowInputReadersV1(value, sharedTool);
      const node = { type: "componentScene" as const, surfaceId: fixture.scene.surfaceId, controllerId: fixture.scene.controllerId, componentKind: "ink-canvas" as const, inkCanvas: { ...fixture.scene, documentJson: JSON.stringify({ ...fixture.document, blocks: [] }), selectionJson: "[]", activeUtility: "selectDirect", viewMode: "composite" as const, interactive: true } };
      return <WindowActiveUtilityContext.Provider value={{ surfaceId: node.surfaceId, utilityId: null, read: readers.readWindowUtility, readTool: readers.readTool }}>
        <InkCanvasHost node={node} onAction={action => {
          actions[index]!.push(action.action);
          if (action.action !== "inkApplyEvents") return;
          const { phase, eventsJson } = action.args as { phase: string; eventsJson: string };
          phases.push(phase);
          if (phase === "commit") committed.push(JSON.parse(eventsJson).at(-1)?.block.points);
        }} />
      </WindowActiveUtilityContext.Provider>;
    };
    const view = render(<ShellScopeProvider scope={scope}>{pane(cell, 0)}{pane(sibling, 1)}</ShellScopeProvider>);
    const end = beginActiveInput(sharedTool);
    let resolve!: (outcome: { kind: string }) => void;
    const command = new Promise<{ kind: string }>(done => { resolve = done; });
    barrier.track("setActiveTool", "user", command);
    const roots = view.container.querySelectorAll("[data-surface-id]");
    const { down, moves, points } = fixture.heldStroke;
    for (const root of roots) fireEvent.pointerDown(root, { button: 0, pointerId: 19, clientX: down[0], clientY: down[1] });
    for (const [clientX, clientY] of moves) fireEvent.pointerMove(roots[0]!, { buttons: 1, pointerId: 19, clientX, clientY });
    const finish = release === "pointercancel" ? fireEvent.pointerCancel : fireEvent.pointerUp;
    finish(roots[0]!, { button: 0, pointerId: 19, clientX: moves.at(-1)![0], clientY: moves.at(-1)![1] });
    expect(actions).toEqual([[], ["interactionSelect"]]);
    await act(async () => { if (kind === "applied") sharedTool.write("pencil", null); end(); resolve({ kind }); await command; });
    await act(async () => { await new Promise(done => setTimeout(done, 10)); });
    expect(phases).toEqual(expected);
    expect(committed).toEqual(expected.includes("commit") ? [points] : []);
    expect(actions[1]).toEqual(["interactionSelect"]);
  });

  it.each(fixture.utilityAuthority)("$id routes the first pointer through the owned registers", ({ scene, register, action }) => {
    const toolId = register.toolId;
    const readTool = toolId === undefined ? undefined : () => ({ value: toolId, generation: 1, revision: 1, pending: false });
    const { actions, root } = mountHost(scene, true, "composite", "[]", { surfaceId: register.surfaceId, utilityId: register.utilityId, readTool }, { ...fixture.document, blocks: [] });
    fireEvent.pointerDown(root, { button: 0, pointerId: 19, clientX: 80, clientY: 100 });
    expect(actions.at(-1)?.action).toBe(action);
  });

  it("draws through a rendered block while Pencil owns the pointer", () => {
    const law = fixture.blockPointer;
    const { actions, root } = mountHost(law.drawUtility);
    const block = root.querySelector(`[data-ink-block-id="${law.renderedTarget}"]`)!;
    fireEvent.pointerDown(block, { button: 0, pointerId: 19, clientX: law.down.x, clientY: law.down.y });
    fireEvent.pointerMove(block, { buttons: 1, pointerId: 19, clientX: law.move.x, clientY: law.move.y });
    fireEvent.pointerUp(block, { button: 0, pointerId: 19, clientX: law.move.x, clientY: law.move.y });
    expect(actions.filter(({ action }) => action === "interactionSelect")).toEqual([]);
    expect(actions.filter(({ action }) => action === "inkApplyEvents").map(({ args }) => args.phase)).toEqual(law.drawPhases);
  });

  it("moves the selected group without replacing its selection", () => {
    const law = fixture.blockPointer;
    const { actions, root } = mountHost(law.moveUtility, true, "composite", JSON.stringify(law.selectedGroup));
    const block = root.querySelector(`[data-ink-block-id="${law.renderedTarget}"]`)!;
    fireEvent.pointerDown(block, { button: 0, pointerId: 21, clientX: law.down.x, clientY: law.down.y });
    fireEvent.pointerMove(block, { buttons: 1, pointerId: 21, clientX: law.move.x, clientY: law.move.y });
    fireEvent.pointerUp(block, { button: 0, pointerId: 21, clientX: law.move.x, clientY: law.move.y });
    expect(actions.filter(({ action }) => action === "interactionSelect")).toEqual([]);
    const committed = actions.find(({ action, args }) => action === "inkApplyEvents" && args.phase === "commit");
    expect(committed).toBeDefined();
    expect(JSON.parse(committed.args.gestureJson)).toEqual(law.moveSemantic);
  });

  it("scales from the original bounds on every resize pointer sample", () => {
    const law = fixture.resizePointer;
    const { actions, root } = mountHost();
    const handle = [...root.querySelectorAll('[style*="nwse-resize"]')].at(law.handle === "se" ? -1 : 0)!;
    fireEvent.pointerDown(handle, { button: 0, pointerId: 23, clientX: law.down.x, clientY: law.down.y });
    for (const move of law.moves) fireEvent.pointerMove(root, { buttons: 1, pointerId: 23, clientX: move.x, clientY: move.y });
    const terminal = law.moves.at(-1)!;
    fireEvent.pointerUp(root, { button: 0, pointerId: 23, clientX: terminal.x, clientY: terminal.y });
    const commit = actions.find(({ action, args }) => action === "inkApplyEvents" && args.phase === "commit");
    expect(commit).toBeDefined();
    const { block } = JSON.parse(commit.args.eventsJson).at(-1);
    expect([block.width, block.height]).toEqual(law.committedSize);
  });

  it("maps a completed rectangle to canonical topology ids", () => {
    const { actions, root } = mountHost("selectMarquee");
    const testCase = caseById("rectangle-marquee");
    fireEvent.pointerDown(root, { button: 0, pointerId: 13, clientX: testCase.gesture.from.x, clientY: testCase.gesture.from.y });
    fireEvent.pointerMove(root, { pointerId: 13, clientX: testCase.gesture.to.x, clientY: testCase.gesture.to.y });
    fireEvent.pointerUp(root, { button: 0, pointerId: 13, clientX: testCase.gesture.to.x, clientY: testCase.gesture.to.y });
    expect(actions.at(-1)).toEqual(expectedAction(testCase));
  });

  it("paints incoming projected raw selection and hover ids", () => {
    const { root } = mountHost();
    const selected = root.querySelector('[data-ink-block-id="text-a"]') as HTMLDivElement;
    const hovered = root.querySelector('[data-ink-block-id="image-b"]') as HTMLDivElement;
    expect(selected.getAttribute("data-shared-border-state")).toBe("active");
    expect(hovered.getAttribute("data-shared-border-state")).toBe("hover");
    for (const block of [selected, hovered]) {
      expect(block.getAttribute("data-shared-border-edges")).toBe("");
      expect(block.className).not.toMatch(/\bring/u);
    }
  });
});
