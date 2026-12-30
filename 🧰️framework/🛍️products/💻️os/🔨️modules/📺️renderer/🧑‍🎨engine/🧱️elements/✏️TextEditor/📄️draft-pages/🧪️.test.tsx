import * as React from "react";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, describe, expect, it } from "vitest";
import pageShrink from "./page-shrink.json";
import { renderToStaticMarkup } from "react-dom/server";
import fixture from "./🔣️.json";
import { draftPageRanges, replaceDraftPage, PagedDraft, DRAFT_PAGE_UNITS } from "./🟦️.tsx";

describe("bounded whole-source pages", () => {
  it("preserves each Unicode scalar and reconstructs the exact draft", () => {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    for (const row of fixture.cases) {
      const ranges = draftPageRanges(row.text, fixture.maximum);
      const pages = ranges.map(([start, end]) => row.text.slice(start, end));
      expect(pages).toEqual(row.pages);
      expect(pages.map(page => decoder.decode(new TextEncoder().encode(page))).join("")).toBe(row.text);
      expect(pages.every(page => page.length <= fixture.maximum)).toBe(true);
    }
  });
  it("changes only the selected page of the original draft", () => {
    const source = "head😀middle😀tail";
    const ranges = draftPageRanges(source, 6);
    const changed = replaceDraftPage(source, ranges[1]!, "edited🌍");
    expect(changed).toBe(source.slice(0, ranges[1]![0]) + "edited🌍" + source.slice(ranges[1]![1]));
    expect(draftPageRanges(changed, 6).map(([a,b]) => changed.slice(a,b)).join("")).toBe(changed);
  });
  it("limits the mounted textarea while retaining all page choices", () => {
    const value = "x".repeat(DRAFT_PAGE_UNITS * 2) + "end";
    const markup = renderToStaticMarkup(<PagedDraft value={value} onChange={() => {}} readOnly={false} label="Source" pageLabel="Page" previousLabel="Previous" nextLabel="Next" />);
    expect(markup).toContain("3 / 3");
    expect(markup).not.toContain("end</textarea>");
    expect(markup.match(/x/g)?.length).toBeLessThan(DRAFT_PAGE_UNITS + 100);
  });
});


afterEach(cleanup);

it(pageShrink.name, () => {
  const head = pageShrink.fill.repeat(DRAFT_PAGE_UNITS);
  let draft = head + pageShrink.last;
  function Editor() {
    const [value, setValue] = React.useState(draft);
    return <PagedDraft value={value} onChange={next => { draft = next; setValue(next); }} readOnly={false} label="Source" pageLabel="Page" previousLabel="Previous" nextLabel="Next" />;
  }
  const view = render(<Editor />);
  const input = view.getByRole("textbox", { name: "Source" }) as HTMLTextAreaElement;
  act(() => { fireEvent.click(view.getByRole("button", { name: "Next" })); });
  expect(input.value).toBe(pageShrink.last);
  act(() => { fireEvent.change(input, { target: { value: "" } }); });
  expect(input.value).toBe(head);
  input.focus(); input.setSelectionRange(0, 0);
  act(() => { fireEvent.change(input, { target: { value: pageShrink.insert + head } }); });
  expect(draft).toBe(pageShrink.insert + head);
  expect((view.getByRole("combobox", { name: "Page" }) as HTMLSelectElement).value).toBe("0");
  expect(input.value.startsWith(pageShrink.insert)).toBe(true);
  expect(document.activeElement).toBe(input);
});
