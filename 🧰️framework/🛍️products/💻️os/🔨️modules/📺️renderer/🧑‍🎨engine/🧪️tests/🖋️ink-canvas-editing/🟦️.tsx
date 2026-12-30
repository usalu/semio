/**
 * 🖋️ React host oracle for the shared InkCanvas editing law consumed by native wgpu tests.
 */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createElement } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { Surface } from "@semio-tech/ui-react";
import { WindowActiveUtilityContext } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useInkSessionState } from "../../🧱️elements/🖋️InkCanvasHost/🧰️ink-session-state/🟦️.ts";
import noteOwnership from "../../../../../../../../✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/input-ownership.json";
import { InkCanvasHost } from "../../🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { inkCanvasEditingFixtureUrl } from "@semio-tech/ui/testing/fixtures";

const suiteRoot = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(suiteRoot, "../../../../../../../..");
const law = JSON.parse(readFileSync(inkCanvasEditingFixtureUrl, "utf8")) as any;

function actionEvents(actions: readonly any[]): any[] {
  return actions.filter((action) => action.action === "inkApplyEvents").map((action) => ({ phase: action.args.phase, events: JSON.parse(action.args.eventsJson) }));
}

describe("InkCanvas text and table-cell editing", () => {
  afterEach(() => cleanup());

  for (const row of noteOwnership.cases) {
    it(row.name, () => {
      const node = { type: "componentScene", ...law.scene, surfaceId: row.window, inkCanvas: { ...law.scene.inkCanvas, viewMode: row.mode, interactive: row.interactive } };
      const Probe = () => {
        const { rootRef, readUtility } = useInkSessionState({ node, onAction: () => {} });
        return <div ref={rootRef} data-ink-input>{readUtility()}</div>;
      };
      const readTool = () => ({ value: row.tool, generation: 1, revision: 1, pending: false });
      const view = render(<WindowActiveUtilityContext.Provider value={{ surfaceId: row.window, utilityId: row.utility, readTool }}><Probe /></WindowActiveUtilityContext.Provider>);
      expect(view.container.querySelector("[data-ink-input]")?.textContent).toBe(row.expected);
    });
  }

  it("keeps the empty drawing in a keyboard-scrollable shared frame and scopes each viewport grid", () => {
    const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify({ ...law.document, gridVisible: true }) } };
    const host = (scene: typeof node) => createElement(InkCanvasHost, { node: scene, onAction: () => {} });
    const view = render(host({ ...node, inkCanvas: undefined }));
    const message = view.container.querySelector<HTMLElement>('[role="status"][tabindex="0"]');
    expect(message?.querySelector("[data-shared-border-frame] [data-shared-border-cell]")?.textContent?.trim()).toBeTruthy();
    view.rerender(<>{host(node)}{host({ ...node, surfaceId: "second" })}</>);
    const patterns = [...view.container.querySelectorAll("pattern")];
    expect(patterns).toHaveLength(2);
    expect(new Set(patterns.map(pattern => pattern.id)).size).toBe(2);
    for (const pattern of patterns) {
      expect(pattern.querySelector("path")?.getAttribute("stroke")).toBe("var(--border)");
      expect(pattern.closest("svg")?.querySelector("rect")?.getAttribute("fill")).toBe(`url(#${pattern.id})`);
    }
  });

  it("uses the containing window for ink blocks and pane glass for the open editor", () => {
    const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify(law.document) } };
    const { container } = render(createElement(Surface, { level: "window" }, createElement(InkCanvasHost, { node, onAction: () => {} } as any)));
    const root = container.querySelector<HTMLElement>("[data-surface-id]")!;
    expect(root.dataset.level).toBe("window");
    expect(root.classList.contains("bg-transparent")).toBe(true);
    expect(root.querySelector("[data-ink-block-id]")?.classList.contains("ui-surface")).toBe(true);
    fireEvent.doubleClick(root, { clientX: law.gestures.text.x, clientY: law.gestures.text.y });
    const editor = root.querySelector("[data-ink-editor-overlay]");
    expect(editor?.getAttribute("data-level")).toBe("pane");
    expect(editor?.classList.contains("ui-glass")).toBe(true);
  });

  it("commits text on blur, advances table cells on Enter and Tab, and cancels text on Escape", () => {
    const actions: any[] = [];
    const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify(law.document) } };
    const rendered = render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any));
    const root = rendered.container.querySelector(`[data-surface-id="${law.scene.surfaceId}"]`) as HTMLDivElement;
    Object.defineProperty(root, "getBoundingClientRect", { value: () => ({ x: 0, y: 0, left: 0, top: 0, right: law.viewport.width, bottom: law.viewport.height, width: law.viewport.width, height: law.viewport.height, toJSON: () => ({}) }) });

    fireEvent.doubleClick(root, { clientX: law.gestures.text.x, clientY: law.gestures.text.y });
    const textEditor = root.querySelector('[contenteditable="true"]') as HTMLDivElement;
    expect(textEditor).not.toBeNull();
    textEditor.innerHTML = `<div>${law.gestures.text.replacement}</div>`;
    fireEvent.blur(textEditor);
    expect(actionEvents(actions)[0]).toEqual({ phase: law.expected.phase, events: [law.expected.textEvent] });

    fireEvent.doubleClick(root, { clientX: law.gestures.table.x, clientY: law.gestures.table.y });
    const tableEditor = root.querySelector("input") as HTMLInputElement;
    expect(tableEditor.value).toBe("b");
    const cellClipboard = { items: [], getData: () => law.gestures.table.replacement };
    const paste = new Event("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(paste, "clipboardData", { value: cellClipboard });
    expect(tableEditor.dispatchEvent(paste)).toBe(true);
    expect(actionEvents(actions)).toHaveLength(1);
    fireEvent.change(tableEditor, { target: { value: law.gestures.table.replacement } });
    fireEvent.keyDown(tableEditor, { key: "Enter" });
    expect(actionEvents(actions)[1]).toEqual({ phase: law.expected.phase, events: [law.expected.tableEvent] });
    expect((root.querySelector("input") as HTMLInputElement).value).toBe("c");

    const enteredDocument = { ...law.document, blocks: law.document.blocks.map((block: any) => (block.id === law.expected.tableEvent.blockId ? law.expected.tableEvent.block : block)) };
    const advancedNode = { ...node, inkCanvas: { ...node.inkCanvas, documentJson: JSON.stringify(enteredDocument) } };
    rendered.rerender(createElement(InkCanvasHost, { node: advancedNode, onAction: (action: unknown) => actions.push(action) } as any));
    const advancedTableEditor = root.querySelector("input") as HTMLInputElement;
    fireEvent.change(advancedTableEditor, { target: { value: "z" } });
    fireEvent.keyDown(advancedTableEditor, { key: "Tab" });
    expect(actionEvents(actions)[2]).toEqual({ phase: law.expected.phase, events: [law.expected.tableTabEvent] });
    expect(root.querySelector("input")).toBeNull();

    const beforeCancel = actionEvents(actions).length;
    fireEvent.doubleClick(root, { clientX: law.gestures.text.x, clientY: law.gestures.text.y });
    const cancelled = root.querySelector('[contenteditable="true"]') as HTMLDivElement;
    cancelled.innerHTML = "<div>cancelled</div>";
    fireEvent.keyDown(cancelled, { key: "Escape" });
    expect(root.querySelector('[contenteditable="true"]')).toBeNull();
    expect(actionEvents(actions)).toHaveLength(beforeCancel);
  });

  it("keeps the text editor and selection active through a formatting pointerdown", () => {
    const actions: unknown[] = [];
    const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify(law.document) } };
    const rendered = render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any));
    const root = rendered.container.querySelector(`[data-surface-id="${law.scene.surfaceId}"]`) as HTMLDivElement;
    fireEvent.doubleClick(root, { clientX: law.gestures.text.x, clientY: law.gestures.text.y });
    const editor = root.querySelector('[contenteditable="true"]') as HTMLDivElement;
    editor.innerHTML = `<div>${law.gestures.text.replacement}</div>`;
    expect(document.activeElement).toBe(editor);

    fireEvent.pointerDown(rendered.getByRole("button", { name: "Bold" }), { pointerId: 1, button: 0 });

    expect({
      editorOwnsFocus: document.activeElement === editor,
      committedEvents: actionEvents(actions).length,
    }).toEqual(law.expected.formattingPointer);
    fireEvent.blur(editor);
    expect(actionEvents(actions)).toEqual([{ phase: law.expected.phase, events: [law.expected.textEvent] }]);
  });

  it("opens the delivered body cell when the rendered table differs from its world hit box", () => {
    const actions: unknown[] = [];
    const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify(law.document) } };
    const rendered = render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any));
    const table = rendered.container.querySelector('[data-ink-block-id="table-b"] table') as HTMLTableElement;
    const cell = table.tBodies[0]!.rows[0]!.cells[0]!;
    expect(cell.textContent).toBe("b");
    fireEvent.doubleClick(cell, { clientX: law.gestures.blur.x, clientY: law.gestures.blur.y });
    const editor = rendered.container.querySelector("[data-ink-editor-overlay] input") as HTMLInputElement | null;
    expect(editor?.value).toBe(cell.textContent);
    expect(actionEvents(actions)).toHaveLength(0);
    fireEvent.change(editor!, { target: { value: law.gestures.table.replacement } });
    fireEvent.blur(editor!);
    expect(actionEvents(actions)).toEqual([{ phase: law.expected.phase, events: [law.expected.tableEvent] }]);
  });
});
