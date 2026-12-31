/** 🔎️ An app's declared find in a rendered document: the query field takes the keyboard once its panel mounts, and Escape gives it back to the canvas. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { focusAppFindFieldV1, windowFindOwnsTargetV1, focusWindowFindV1, installAppFindEscapeV1 } from "../../🔎️app-find/🟦️.ts";

afterEach(cleanup);

const find = { panelTabId: "notes.find", fieldKey: "notes-find.query" };

it("focuses and selects the query field, also when the panel mounts later", () => {
  const { container } = render(<div />);
  const paints: (() => void)[] = [];
  focusAppFindFieldV1(container, find.fieldKey, { panel: () => container.querySelector("section"), schedule: (work) => paints.push(work) });
  expect(paints.length).toBe(1);
  const field = document.createElement("input");
  field.setAttribute("data-ui-node-key", find.fieldKey);
  field.value = "word";
  const panel = document.createElement("section");
  panel.append(field);
  container.append(panel);
  paints.shift()!();
  expect(document.activeElement).toBe(field);
  expect([field.selectionStart, field.selectionEnd]).toEqual([0, 4]);
});

it("waits for the query to become operable after the panel mounts", () => {
  const { container } = render(<input data-ui-node-key={find.fieldKey} disabled />);
  const field = container.querySelector("input")!;
  const paints: (() => void)[] = [];
  focusAppFindFieldV1(container, find.fieldKey, { schedule: work => paints.push(work) });
  expect(document.activeElement).toBe(document.body);
  expect(paints).toHaveLength(1);
  field.disabled = false;
  paints.shift()!();
  expect(document.activeElement).toBe(field);
});

it("returns Escape to the canvas that last held the keyboard", () => {
  const { container } = render(
    <div data-shell-id="outer">
      <div data-shell-id="nested">
        <div data-window-instance-id="nested" tabIndex={0} />
        <div data-panel-visible="true" data-active-tab-id="notes.find"><input id="nested-query" data-ui-node-key="notes-find.query" /></div>
      </div>
      <div data-window-instance-id="first" tabIndex={0} />
      <div data-window-instance-id="second" tabIndex={0} />
      <div data-panel-visible="true" data-active-tab-id="notes.find"><input id="query" data-ui-node-key="notes-find.query" /></div>
      <div data-panel-visible="true" data-active-tab-id="other"><input id="other" data-ui-node-key="notes-find.query" /></div>
    </div>,
  );
  const remove = installAppFindEscapeV1(container.firstElementChild as HTMLElement, find, (work) => work());
  const field = container.querySelector<HTMLInputElement>("#query")!;
  const other = container.querySelector<HTMLInputElement>("#other")!;
  const nested = container.querySelector<HTMLInputElement>("#nested-query")!;
  const second = container.querySelector<HTMLElement>("[data-window-instance-id=second]")!;
  second.focus();
  container.querySelector<HTMLElement>("[data-window-instance-id=nested]")!.focus();
  nested.focus();
  fireEvent.keyDown(nested, { key: "Escape" });
  expect(document.activeElement).toBe(nested);
  other.focus();
  fireEvent.keyDown(other, { key: "Escape" });
  expect(document.activeElement).toBe(other);
  field.focus();
  fireEvent.keyDown(field, { key: "Escape" });
  expect(document.activeElement).toBe(second);
  remove();
});

it("focuses the originating window and cancels a stale request", () => {
  const { container } = render(<div>
    <div data-slot="window" id="first"><div data-slot="window-body" /><div data-slot="search" data-active="true"><input data-slot="input" id="xlsx-find/first/sheet" /></div></div>
    <div data-slot="window" id="second"><div data-slot="window-body" /><div data-slot="search" data-active="true"><input data-slot="input" id="xlsx-find/second/sheet" /></div></div>
  </div>);
  let current = true;
  const paints: (() => void)[] = [];
  focusWindowFindV1(container, "second", "xlsx-find/", () => current, work => paints.push(work));
  expect(document.activeElement?.id).toBe("xlsx-find/second/sheet");
  document.activeElement instanceof HTMLElement && document.activeElement.blur();
  const second = container.querySelector<HTMLInputElement>('[id="xlsx-find/second/sheet"]')!;
  second.remove();
  focusWindowFindV1(container, "second", "xlsx-find/", () => current, work => paints.push(work));
  current = false;
  container.querySelector('[data-slot="window"]#second [data-slot="search"]')!.append(second);
  paints.shift()!();
  expect(document.activeElement).not.toBe(second);
});

it("keeps worksheet focus in the originating shell when window ids collide", () => {
  const { container } = render(<main data-shell-id="owner">
    <section data-shell-id="nested"><div data-slot="window" id="sheet"><div data-slot="search" data-active="true"><input data-slot="input" id="xlsx-find/nested" /></div></div></section>
    <div data-slot="window" id="sheet"><div data-slot="search" data-active="true"><input data-slot="input" id="xlsx-find/owner" /></div></div>
  </main>);
  const root = container.firstElementChild as HTMLElement;
  expect(windowFindOwnsTargetV1(root, "sheet", "xlsx-find/", container.querySelector('[id="xlsx-find/nested"]'), true)).toBe(false);
  focusWindowFindV1(root, "sheet", "xlsx-find/", () => true);
  expect(document.activeElement?.id).toBe("xlsx-find/owner");
});

it("asks the originating window to unfold its search pane", () => {
  const { container } = render(<div data-slot="window" id="sheet"><div data-slot="window-body" /><div data-slot="search"><input data-slot="input" id="xlsx-find/sheet/tab" /></div></div>);
  const body = container.querySelector('[data-slot="window-body"]')!;
  let revealed = 0;
  body.addEventListener("ui-search-line-reveal", () => { revealed++; });
  const paints: (() => void)[] = [];
  focusWindowFindV1(container, "sheet", "xlsx-find/", () => true, work => paints.push(work));
  expect(revealed).toBe(1);
  container.querySelector('[data-slot="search"]')!.setAttribute("data-active", "true");
  paints.shift()!();
  expect(document.activeElement?.id).toBe("xlsx-find/sheet/tab");
});

it("admits a clean grid input and the query in the originating window", () => {
  const { container } = render(<div>
    <div data-slot="window" id="sheet">
      <div role="gridcell" data-table-column-index="0"><input id="cell" data-ui-node-id="cell" /></div>
      <input id="formula" data-ui-node-id="formula" />
      <div data-slot="search"><input data-slot="input" id="xlsx-find/sheet/tab" /></div>
    </div>
    <div data-slot="window" id="other"><div data-slot="search"><input data-slot="input" id="xlsx-find/other/tab" /></div></div>
  </div>);
  const owns = (id: string, editable = true) => windowFindOwnsTargetV1(container, "sheet", "xlsx-find/", container.querySelector<HTMLInputElement>(`[id="${id}"]`), editable);
  expect(owns("cell")).toBe(true);
  container.querySelector("#cell")!.setAttribute("data-draft-dirty", "true");
  expect(owns("cell")).toBe(false);
  expect(owns("formula")).toBe(false);
  expect(owns("xlsx-find/sheet/tab")).toBe(true);
  expect(owns("xlsx-find/other/tab")).toBe(false);
  expect(owns("other", false)).toBe(false);
  expect(owns("sheet", false)).toBe(true);
});
