import { act, createElement } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { inkCanvasEditingFixtureUrl } from "@semio-tech/ui/testing/fixtures";
import { readFileSync } from "node:fs";
import { InkCanvasHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { LocalDocumentOwnerContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { useInkTestViewport } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-test-viewport/🟦️.ts";
const law = JSON.parse(readFileSync(inkCanvasEditingFixtureUrl, "utf8"));
const owner = (document: string) => ({ id: document, active: true, recoveryDocumentId: document, identity: { pluginId: "note", appId: "editor", sessionInstanceId: 1, runtimeKey: document, clientInstanceId: document }, subscribeRecovery: () => () => {}, subscribeRetirement: () => () => {} });
const node = { type: "componentScene", ...law.scene, inkCanvas: { ...law.scene.inkCanvas, documentJson: JSON.stringify(law.document) } };
const edits = (actions: any[]) => actions.filter(a => a.action === "inkApplyEvents");
describe("table draft document authority", () => {
  useInkTestViewport(law.viewport); afterEach(() => { cleanup(); sessionStorage.clear(); });
  it("never recovers another host document with the same canvas and block ids, but recovers its own", () => {
    const actions: any[] = []; const a = owner("doc-a"), b = owner("doc-b");
    const make = (value: any) => render(createElement(LocalDocumentOwnerContext.Provider, { value }, createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any)));
    const first = make(a); fireEvent.doubleClick(first.container.querySelector('[data-ink-block-id="table-b"] tbody td')!);
    fireEvent.change(first.container.querySelector("#ink-table-cell-editor")!, { target: { value: "owned-draft" } }); first.unmount();
    const foreign = make(b); expect(edits(actions)).toHaveLength(0); foreign.unmount();
    make(a); expect(edits(actions)).toHaveLength(1); expect(JSON.stringify(edits(actions)[0])).toContain("owned-draft");
  });
  it("rekeys an open editor when the attached recovery identity changes", () => {
    const listeners = new Set<() => void>(); const current = { ...owner("doc-a"), subscribeRecovery: (fn: () => void) => { listeners.add(fn); return () => listeners.delete(fn); } };
    const view = render(createElement(LocalDocumentOwnerContext.Provider, { value: current }, createElement(InkCanvasHost, { node, onAction: () => {} } as any)));
    fireEvent.doubleClick(view.container.querySelector('[data-ink-block-id="table-b"] tbody td')!);
    fireEvent.change(view.container.querySelector("#ink-table-cell-editor")!, { target: { value: "private-a" } });
    act(() => { current.recoveryDocumentId = "doc-b"; for (const listener of listeners) listener(); });
    const input = view.container.querySelector("#ink-table-cell-editor") as HTMLInputElement;
    expect(input.value).not.toBe("private-a");
    fireEvent.change(input, { target: { value: "private-b" } });
    const values = Array.from({ length: sessionStorage.length }, (_, i) => sessionStorage.getItem(sessionStorage.key(i)!));
    expect(values.some(value => value?.includes("private-a"))).toBe(true);
    expect(values.some(value => value?.includes("private-b"))).toBe(true);
  });
  it("does not recover or write checkpoints without a resolved host owner", () => {
    const actions: any[] = []; const view = render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any));
    fireEvent.doubleClick(view.container.querySelector('[data-ink-block-id="table-b"] tbody td')!); fireEvent.change(view.container.querySelector("#ink-table-cell-editor")!, { target: { value: "unowned" } });
    expect(sessionStorage.length).toBe(0); view.unmount();
    render(createElement(InkCanvasHost, { node, onAction: (action: unknown) => actions.push(action) } as any)); expect(edits(actions)).toHaveLength(0);
  });
});
