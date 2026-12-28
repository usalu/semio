/** 🧪️ The view-aid overlay exposes its rulers as buttons and its guides as sliders, and announces nothing before an edit. */
import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { guideActionArgs, ViewAidsOverlay } from "../🟦️.tsx";
import { observedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🧲️view-aids/🔣️.json";

const documentJson = JSON.stringify({ canvas: { x: 0, y: 0, width: 512, height: 512 }, guides: fixture.picks[0]!.guides, layers: [] });
const render = (rulers: boolean, guides: boolean) => renderToStaticMarkup(
  <ViewAidsOverlay documentJson={documentJson} assetExtentsJson="{}" aids={{ rulers, grid: false, gridSpacing: 32, guides, snapping: true, autoSelect: true }} grabGuides camera={observedCameraRefV1({ x: 0, y: 0, zoom: 1 })} container={{ current: null }} dispatch={() => {}} onWheel={() => {}} />,
);

test("shown rulers and guides are reachable controls", () => {
  const html = render(true, true);
  expect(html.match(/role="button"/g)).toHaveLength(2);
  expect(html.match(/role="slider"/g)).toHaveLength(fixture.picks[0]!.guides.length);
  expect(html).toContain('role="status"');
});

test("hidden rulers and guides leave no controls behind", () => {
  const html = render(false, false);
  expect(html).not.toContain('role="button"');
  expect(html).not.toContain('role="slider"');
});

test("released drags become the arguments the guide commands decode", () => {
  for (const row of fixture.drags) {
    if (!("edit" in row) || !row.edit) continue;
    const edit = row.edit as Parameters<typeof guideActionArgs>[0];
    const args = guideActionArgs(edit);
    expect("position" in args).toBe(false);
    if (edit.action !== "removeGuide") expect(args.value).toBe(edit.position);
  }
});
