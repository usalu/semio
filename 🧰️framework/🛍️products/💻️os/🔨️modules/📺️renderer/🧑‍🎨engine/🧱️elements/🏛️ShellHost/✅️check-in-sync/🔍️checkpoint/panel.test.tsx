import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { SharedCheckpointPanelV1 } from "./panel.tsx";

test("shared checkpoint panel requires a scoped document and localizes its control", () => {
  const core = { openDocumentSessionsRef: { current: new Map([["shared", { scope: { spaceId: "s", documentId: "d" } }]]) }, observeMountedCheckpointV1: async () => ({}) } as never;
  expect(renderToStaticMarkup(<SharedCheckpointPanelV1 core={core} runtimeKey={null} locale="en" />)).toBe("");
  expect(renderToStaticMarkup(<SharedCheckpointPanelV1 core={core} runtimeKey="shared" locale="en" />)).toContain("Check checkpoint");
  expect(renderToStaticMarkup(<SharedCheckpointPanelV1 core={core} runtimeKey="shared" locale="de" />)).toContain("Checkpoint prüfen");
});

test("observation can be cancelled and retried", async () => {
  const { JSDOM } = await import("jsdom");
  const { act } = await import("react");
  const { createRoot } = await import("react-dom/client");
  const dom = new JSDOM("<div id='root'></div>");
  const before = { window: globalThis.window, document: globalThis.document };
  Object.assign(globalThis, { window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true });
  let signal: AbortSignal | undefined, calls = 0;
  const core = { openDocumentSessionsRef: { current: new Map([["shared", { scope: { spaceId: "s", documentId: "d" } }]]) }, observeMountedCheckpointV1: (_scope: unknown, next: AbortSignal) => { signal = next; calls++; return calls === 1 ? new Promise(() => {}) : calls === 2 ? Promise.reject(Error("unavailable")) : Promise.resolve({ checkpointId: "abc", head: 7 }); } } as never;
  const node = dom.window.document.getElementById("root")!, view = createRoot(node);
  try {
    await act(async () => view.render(<SharedCheckpointPanelV1 core={core} runtimeKey="shared" locale="en" />));
    const click = async () => act(async () => { node.querySelector("button")!.dispatchEvent(new dom.window.MouseEvent("click", { bubbles: true })); });
    await click(); expect(node.textContent).toContain("Checking checkpoint");
    await click(); expect(signal?.aborted).toBe(true); expect(node.textContent).toContain("Check cancelled");
    await click(); expect(node.textContent).toContain("Could not check"); expect(node.textContent).toContain("Retry");
    await click(); expect(node.textContent).toContain("abc"); expect(node.textContent).toContain("7");
  } finally { await act(async () => view.unmount()); Object.assign(globalThis, before); delete (globalThis as any).IS_REACT_ACT_ENVIRONMENT; dom.window.close(); }
});
