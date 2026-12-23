/** 🌳️ The canvas outline reads the app's meta layer, maps its keys, pages without selecting and is a multi select listbox to a role query. */
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../../../../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🌳️outline/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { CanvasOutlineV1, canvasOutlinePageArgsV1, canvasOutlineStepV1, canvasOutlineV1 } from "../../🌳️outline/🟦️.tsx";

const outline = { label: "Layers", hint: "", domainId: "strokes", granularity: "stroke", total: 3, offset: 0, before: null, after: null, page: { domainId: "options", granularity: "option", keep: ["unit:mm"], anchor: "b", step: 50 }, ...fixture.expected.en };
const layersJson = JSON.stringify([{ id: "meta:utility", role: "meta", outline }]);

describe("canvas outline", () => {
  afterEach(cleanup);

  it("reads the outline of the meta layer", () => {
    expect(canvasOutlineV1(layersJson)).toEqual(outline);
    expect(canvasOutlineV1("[]")).toBeNull();
  });

  it("maps each key of the fixture", () => {
    for (const step of fixture.steps) expect(canvasOutlineStepV1(outline, step.from, step.key, false), step.key).toMatchObject({ activeId: step.activeId, select: step.select, leave: step.leave });
    for (const key of fixture.ignored) expect(canvasOutlineStepV1(outline, "a", key, false)).toBeNull();
  });

  it("pages beyond the shown window without selecting", () => {
    expect(canvasOutlineStepV1({ ...outline, after: "d" }, "c", "ArrowDown", false)).toMatchObject({ activeId: "d", select: null, page: 50 });
    expect(canvasOutlinePageArgsV1(outline, 50)).toEqual({ domainId: "options", targets: JSON.stringify([{ granularity: "option", id: "unit:mm" }, { granularity: "option", id: "outline:50:b" }]), merge: "replace", method: "pick" });
  });

  it("is a multi select listbox to an accessibility query", () => {
    const onSelect = vi.fn();
    render(createElement(CanvasOutlineV1, { layersJson, onSelect, onLeave: vi.fn() }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    expect(list.getAttribute("aria-multiselectable")).toBe("true");
    expect(screen.getAllByRole("option").map((option) => option.getAttribute("aria-selected"))).toEqual(["false", "true", "false"]);
    expect(screen.getByRole("status").textContent).toBe(fixture.expected.en.summary);
    fireEvent.keyDown(list, { key: "ArrowDown" });
    fireEvent.keyDown(list, { key: " " });
    expect(onSelect).toHaveBeenCalledWith({ domainId: "strokes", targets: JSON.stringify([{ granularity: "stroke", id: "c" }]), merge: "invertive", method: "pick" });
  });
});
