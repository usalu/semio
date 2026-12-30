/** 🈳️ A surface with nothing to show says so centred over itself and offers its starts as real buttons. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import Ajv2020 from "ajv/dist/2020";
import { afterEach, expect, it } from "vitest";
import { canvasEmptyStateV1 } from "../../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import { SurfaceEmptyStateOverlayV1, SurfaceStartsContextV1, surfaceEmptyStateV1 } from "../../🟦️.tsx";
import schema from "../../🧬️schema/🔣️.json";
import cases from "../../🧫️fixtures/surface-layout.json";
import fixture from "../../🧫️fixtures/🔣️.json";

afterEach(cleanup);

const examples = (count: number) => Array.from({ length: count }, (_, index) => ({ id: `e${index}`, label: `Example ${index}` }));

it("reads exactly what the schema admits, as Ajv judges it", () => {
  const validate = new Ajv2020().compile(schema);
  for (const state of fixture.valid) {
    expect(validate(state)).toBe(true);
    expect(surfaceEmptyStateV1(state)).toEqual({ actions: [], ...state });
  }
  for (const state of fixture.invalid) {
    expect(validate(state)).toBe(false);
    expect(surfaceEmptyStateV1(state)).toBeNull();
  }
  expect([surfaceEmptyStateV1(undefined), surfaceEmptyStateV1({}), surfaceEmptyStateV1({ message: "" })]).toEqual([null, null, null]);
});

it("reads the state off the canvas meta layer", () => {
  const state = fixture.valid[0]!;
  expect(canvasEmptyStateV1(JSON.stringify([{ id: "meta:empty", role: "meta", emptyState: state }]))).toEqual(state);
  expect(canvasEmptyStateV1("[]")).toBeNull();
});

for (const state of fixture.valid.slice(0, 2)) it(`draws "${state.message}" with one named button per start`, () => {
  const ran: unknown[] = [];
  const loaded: string[] = [];
  const view = render(
    <SurfaceStartsContextV1.Provider value={{ examples: examples(1), loadExample: (id) => void loaded.push(id) }}>
      <SurfaceEmptyStateOverlayV1 state={surfaceEmptyStateV1(state)!} run={(action, args) => void ran.push([action, args])} />
    </SurfaceStartsContextV1.Provider>,
  );
  expect(view.getByRole("status").textContent).toBe(state.message);
  expect(view.getByRole("group", { name: state.message })).toBeTruthy();
  const buttons = [...view.container.querySelectorAll<HTMLButtonElement>("button")];
  expect(buttons.map((button) => button.textContent)).toEqual(state.actions!.map((entry) => entry.label));
  expect(buttons.every((button) => button.className.includes("min-h-11"))).toBe(true);
  for (const button of buttons) fireEvent.click(button);
  expect(ran).toEqual([["createEntity", { kind: "storey" }], ["openArtifactFile", {}]]);
  expect(loaded).toEqual(["e0"]);
});

it("asks which example when there are several and offers none without one", () => {
  const loaded: string[] = [];
  const state = surfaceEmptyStateV1(fixture.valid[0])!;
  const at = (count: number) => (
    <SurfaceStartsContextV1.Provider value={{ examples: examples(count), loadExample: (id) => void loaded.push(id) }}>
      <SurfaceEmptyStateOverlayV1 state={state} run={() => {}} />
    </SurfaceStartsContextV1.Provider>
  );
  const view = render(at(2));
  const toggle = () => view.container.querySelector<HTMLButtonElement>('[data-empty-action="loadExample"]')!;
  expect(toggle().getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(toggle());
  expect(toggle().getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(view.getByText("Example 1"));
  expect(loaded).toEqual(["e1"]);
  view.rerender(at(0));
  expect(view.container.querySelector('[data-empty-action="loadExample"]')).toBeNull();
  view.rerender(at(2));
  fireEvent.click(toggle());
  view.rerender(at(0));
  view.rerender(at(2));
  expect(toggle().getAttribute("aria-expanded")).toBe("false");
});

it("offers the kept documents when the shell has some", () => {
  let opened = 0;
  const view = render(
    <SurfaceStartsContextV1.Provider value={{ examples: [], loadExample: () => {}, openRecent: { label: "Recent Documents…", run: () => void (opened += 1) } }}>
      <SurfaceEmptyStateOverlayV1 state={{ message: "Empty", actions: [] }} run={() => {}} />
    </SurfaceStartsContextV1.Provider>,
  );
  fireEvent.click(view.getByRole("button", { name: "Recent Documents…" }));
  expect(opened).toBe(1);
});

it.each(cases)("keeps the $language example picker in one frame at $width", ({ examples, language }) => {
  const state = surfaceEmptyStateV1(fixture.valid[language === "en" ? 0 : 1])!;
  const loaded: string[] = [];
  const view = render(<SurfaceStartsContextV1.Provider value={{ examples: examples.map(label => ({ label, id: label })), loadExample: id => loaded.push(id) }}>
    <SurfaceEmptyStateOverlayV1 state={state} run={() => {}} />
  </SurfaceStartsContextV1.Provider>);
  const toggle = view.container.querySelector<HTMLButtonElement>('[data-empty-action="loadExample"]')!;
  fireEvent.click(toggle);
  const group = view.getByRole("group");
  expect(group.querySelectorAll("[data-shared-border-frame]")).toHaveLength(1);
  expect(group.querySelectorAll("[data-shared-border-wrap]")).toHaveLength(2);
  const last = view.getByRole("button", { name: examples[1]! });
  expect(last.parentElement?.id).toBe(toggle.getAttribute("aria-controls"));
  last.focus();
  fireEvent.keyDown(last, { key: "Escape" });
  expect(document.activeElement).toBe(toggle);
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  expect(loaded).toEqual([]);
  fireEvent.click(toggle);
  fireEvent.click(view.getByRole("button", { name: examples[1]! }));
  expect(loaded).toEqual([examples[1]]);
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
});

it("stands centred at the lower edge on an opaque box that only takes clicks on its buttons", () => {
  const view = render(<SurfaceEmptyStateOverlayV1 state={surfaceEmptyStateV1(fixture.valid[0])!} run={() => {}} />);
  const place = view.container.querySelector<HTMLElement>("[data-surface-empty-state]")!;
  const box = view.container.querySelector<HTMLElement>("[data-surface-empty-box]")!;
  expect(box.parentElement).toBe(place);
  for (const name of ["absolute", "inset-0", "flex-col", "items-center", "justify-end", "pt-16", "pb-10", "pointer-events-none"]) expect(place.classList.contains(name), name).toBe(true);
  for (const name of ["bg-background", "max-w-full", "max-h-full", "overflow-y-auto", "pointer-events-none", "[&_button]:pointer-events-auto"]) expect(box.classList.contains(name), name).toBe(true);
  expect(box.querySelectorAll("button").length).toBeGreaterThan(0);
});

it("hands the focus back to its surface when the first content takes it away", () => {
  const state = surfaceEmptyStateV1(fixture.valid[0])!;
  const at = (empty: boolean) => <div tabIndex={0} data-testid="surface">{empty && <SurfaceEmptyStateOverlayV1 state={state} run={() => {}} />}</div>;
  const view = render(at(true));
  const button = view.container.querySelector<HTMLButtonElement>("button")!;
  button.focus();
  expect(document.activeElement).toBe(button);
  view.rerender(at(false));
  expect(document.activeElement).toBe(view.container.querySelector("[data-testid=surface]"));
});
