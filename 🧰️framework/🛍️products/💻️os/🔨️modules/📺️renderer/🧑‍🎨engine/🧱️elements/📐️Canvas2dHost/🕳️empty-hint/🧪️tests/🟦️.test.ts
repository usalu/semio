import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { CanvasEmptyHintV1 } from "../🟦️.tsx";

describe("empty canvas hint", () => {
  for (const row of fixture) it(row.layers, () => {
    const html = renderToStaticMarkup(createElement(CanvasEmptyHintV1, { layersJson: row.layers, surface: { current: null } }));
    expect(html.includes("data-canvas-empty-hint")).toBe(row.empty);
  });
});
