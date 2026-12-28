// @vitest-environment jsdom
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { createUiI18nInstance } from "@semio-tech/ui/i18n/instance";
import { afterEach, expect, test } from "vitest";
import fixture from "./🔣️.json";
import { FlowGraphCanvasHost, NodeGraphHost } from "../../🟦️.tsx";

afterEach(cleanup);

test("graph waits for a chosen language and mounts when one is selected", async () => {
  const instance = createUiI18nInstance({ supportedLanguages: fixture.languages });
  const node = { type: "componentScene" as const, surfaceId: fixture.surfaceId, controllerId: fixture.controllerId, componentKind: "node-graph" as const };
  const graph = createElement(NodeGraphHost, { node, onAction: () => {} });
  const view = render(createElement(UiI18nProvider, { instance }, graph));
  expect(view.container.innerHTML).toBe("");
  expect(renderToStaticMarkup(createElement(UiI18nProvider, { instance }, createElement(FlowGraphCanvasHost, {} as never)))).toBe("");
  await act(async () => { await instance.changeLanguage("en"); });
  expect(view.container.querySelector(".semio-node-graph-empty")).not.toBeNull();
});

for (const language of ["en", "de"] as const) test(`configured ${language} SSR retains the graph`, () => {
  const instance = createShellI18nInstance(language);
  try {
    const node = { type: "componentScene" as const, surfaceId: fixture.surfaceId, controllerId: fixture.controllerId, componentKind: "node-graph" as const, nodeGraph: { nodes: [], edges: [], viewport: { x: 0, y: 0, zoom: 1 } } };
    const html = renderToStaticMarkup(createElement(UiI18nProvider, { instance }, createElement(NodeGraphHost, { node, onAction: () => {} })));
    expect(html).toContain('role="application"');
  } finally { disposeShellI18nInstance(instance); }
});
