import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { CanvasOutlineV1, SelectionOutlineV1, canvasOutlinePageArgsV1, selectionOutlineV1, canvasOutlineSelectArgsV1, canvasOutlineStepV1, canvasOutlineV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/🔣️.json" with { type: "json" };

test("the shared canvas outline navigates and selects preview node targets", () => {
  const outline = canvasOutlineV1(JSON.stringify([{ role: "meta", outline: {
    ...fixture.expected.en, rows: fixture.rows, domainId: "graph", granularity: "node",
    total: fixture.rows.length, offset: 0, before: null, after: null,
    page: { domainId: "graph", granularity: "node", keep: [], anchor: "", step: 0 },
  } }]));
  expect(outline).not.toBeNull();
  const step = canvasOutlineStepV1(outline!, fixture.rows[0]!.id, " ", false);
  expect(canvasOutlineSelectArgsV1(outline!, step!.select!)).toEqual({ domainId: "graph", targets: JSON.stringify([{ granularity: "node", id: fixture.rows[0]!.id }]), merge: "invertive", method: "pick" });
  expect(canvasOutlineStepV1(outline!, fixture.rows[0]!.id, "ArrowDown", false)?.activeId).toBe(fixture.rows[1]!.id);
});

test("the shared host exposes localized preview labels and selected state to assistive technology", () => {
  for (const language of ["en", "de"] as const) {
    const outline = { ...fixture.expected[language], rows: fixture.rows, domainId: "graph", granularity: "node", total: fixture.rows.length, offset: 0, before: null, after: null, page: { domainId: "graph", granularity: "node", keep: [], anchor: "", step: 0 } };
    const markup = renderToStaticMarkup(createElement(CanvasOutlineV1, { layersJson: JSON.stringify([{ role: "meta", outline }]), onSelect: () => {}, onLeave: () => {} }));
    const page = new JSDOM(markup).window.document;
    expect(page.querySelector('[role="listbox"]')?.getAttribute("aria-label")).toBe(fixture.expected[language].label);
    expect([...page.querySelectorAll('[role="option"]')].map((row) => [row.textContent?.replace(/^✓ /u, ""), row.getAttribute("aria-selected")])).toEqual(fixture.rows.map((row) => [row.label, String(row.selected)]));
  }
});

test("an absent preview outline adds no keyboard stop in either language", () => {
  for (const language of ["en", "de"] as const) for (const layers of fixture.emptyLayers) {
    const markup = renderToStaticMarkup(createElement(CanvasOutlineV1, { layersJson: JSON.stringify([{ role: "meta", language }, ...layers]), onSelect: () => {}, onLeave: () => {} }));
    const page = new JSDOM(markup).window.document;
    expect(page.querySelector('[role="listbox"]')).toBeNull();
    expect(page.querySelector('[tabindex]')).toBeNull();
  }
});

test("retained world outlines expose the same live labels, rows and paged selection as canvas outlines", () => {
  for (const language of ["en", "de"] as const) {
    const outline = { ...fixture.expected[language], rows: fixture.rows, domainId: "graph", granularity: "node", total: fixture.rows.length + 1, offset: 0, before: null, after: "next", page: { domainId: "preview", granularity: "setting", keep: ["mode"], anchor: "last", step: fixture.rows.length } };
    const fromWorld = selectionOutlineV1(JSON.stringify(outline));
    const fromCanvas = canvasOutlineV1(JSON.stringify([{ role: "meta", outline }]));
    expect(fromWorld).toEqual(fromCanvas);
    const step = canvasOutlineStepV1(fromWorld!, fixture.rows.at(-1)!.id, "ArrowDown", false);
    expect(step?.activeId).toBe("next");
    expect(canvasOutlinePageArgsV1(fromWorld!, step!.page!)).toEqual({ domainId: "preview", targets: JSON.stringify([{ granularity: "setting", id: "mode" }, { granularity: "setting", id: `outline:${fixture.rows.length}:last` }]), merge: "replace", method: "pick" });
    const markup = renderToStaticMarkup(createElement(SelectionOutlineV1, { outline: fromWorld, onSelect: () => {}, onLeave: () => {} }));
    const doc = new JSDOM(markup).window.document;
    expect(doc.querySelector('[role="listbox"]')?.getAttribute("aria-label")).toBe(fixture.expected[language].label);
    expect(doc.querySelector('[role="status"]')?.textContent).toBe(fixture.expected[language].summary);
    for (const invalid of [{ ...outline, page: { ...outline.page, keep: null } }, { ...outline, rows: [null] }]) {
      expect(selectionOutlineV1(JSON.stringify(invalid))).toBeNull();
      expect(canvasOutlineV1(JSON.stringify([{ role: "meta", outline: invalid }]))).toBeNull();
    }
  }
  for (const invalid of [undefined, "", "null", "[]", "{}", "{", '{"rows":[],"page":{}}']) {
    const markup = renderToStaticMarkup(createElement(SelectionOutlineV1, { outline: selectionOutlineV1(invalid), onSelect: () => {}, onLeave: () => {} }));
    expect(new JSDOM(markup).window.document.querySelector('[tabindex]')).toBeNull();
  }
});
