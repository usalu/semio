import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { editorApp, editorPreviewKind, optionsToggle, pairedViewerWindow, viewerApp, viewerPreviewKind, windowBody } from "./browser-layout-window-targets.mjs";

const imported = "local-layout-2::layout-preview";
const switched = "local-layout-2::layout-view-preview";

test("selects the exact imported document's Viewer after its role changes", () => {
  const { document } = new JSDOM(`<body>
    <div data-surface-window-id="layout-preview" data-surface-window-kind-id="layout-preview" data-surface-app-id="${editorApp}"><canvas></canvas></div>
    <div data-surface-window-id="${imported}" data-surface-window-kind-id="layout-preview" data-surface-app-id="${editorApp}"><canvas data-surface-id="spawned:${imported}"></canvas></div>
    <div data-surface-window-id="other::layout-view-preview" data-surface-window-kind-id="layout-view-preview" data-surface-app-id="${viewerApp}"><canvas></canvas></div>
    <div data-surface-window-id="${switched}" data-surface-window-kind-id="layout-view-preview" data-surface-app-id="${viewerApp}"><canvas data-surface-id="actor:${switched}"></canvas></div>
  </body>`).window;
  expect(pairedViewerWindow(imported)).toBe(switched);
  expect(document.querySelector(windowBody(imported, editorPreviewKind, editorApp) + " canvas")?.dataset.surfaceId).toBe("spawned:" + imported);
  expect(document.querySelector(windowBody(switched, viewerPreviewKind, viewerApp) + " canvas")?.dataset.surfaceId).toBe("actor:" + switched);
  expect(document.querySelector(windowBody(switched, viewerPreviewKind, editorApp))).toBe(null);
  expect(() => pairedViewerWindow(editorPreviewKind)).toThrow();
});

test("uses the current shared chrome ID normalization and keeps the owner namespace", () => {
  expect(optionsToggle(imported, "unfold")).toBe("framework.window.localLayout2layoutPreview.measures.unfold");
  expect(optionsToggle(switched, "fold")).toBe("framework.window.localLayout2layoutViewPreview.measures.fold");
});
