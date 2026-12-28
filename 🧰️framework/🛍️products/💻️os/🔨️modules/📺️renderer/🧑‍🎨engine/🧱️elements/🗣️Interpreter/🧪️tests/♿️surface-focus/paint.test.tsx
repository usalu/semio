import { afterEach, beforeAll, afterAll, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { uiI18n } from "@semio-tech/ui-react";
import { observedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { ContentEditingOverlay } from "../../../🖌️Paint2dHost/✍️editing/🔤️content/🟦️.tsx";
import { ViewAidsOverlay } from "../../../🖌️Paint2dHost/📏️view-aids/🟦️.tsx";
import activation from "./activation.json";

const previous = uiI18n.language;
beforeAll(async () => { await uiI18n.changeLanguage("en"); });
afterAll(async () => { if (previous === "en" || previous === "de") await uiI18n.changeLanguage(previous); });
afterEach(cleanup);

it.each(activation)("respects editor activation in paint overlays for %j", ({ activates, ...key }) => {
  const dispatch = vi.fn();
  const options = {
    documentJson: JSON.stringify({ canvas: { x: 0, y: 0, width: 512, height: 512 }, guides: [], layers: [] }),
    assetExtentsJson: "{}", camera: observedCameraRefV1({ x: 0, y: 0, zoom: 1 }), container: { current: null }, dispatch,
  };
  const host = render(<>
    <ViewAidsOverlay {...options} aids={{ rulers: true, grid: false, gridSpacing: 32, guides: true, snapping: true, autoSelect: true }} grabGuides onWheel={() => {}} />
    <ContentEditingOverlay {...options} activeUtility="addText" shapeKind="rectangle" shapeSides={4} textEdit={null} />
    <ContentEditingOverlay {...options} activeUtility="addShape" shapeKind="rectangle" shapeSides={4} textEdit={null} />
  </>);
  const targets = [...host.getAllByRole("button"), ...host.getAllByRole("application")];
  expect(targets).toHaveLength(4);
  for (const target of targets) expect.soft(fireEvent.keyDown(target, key)).toBe(!activates);
  expect(dispatch.mock.calls.map(([id]) => id)).toEqual(activates ? ["addGuide", "addGuide", "beginTextEdit", "addShapeLayer"] : []);
});
