// @vitest-environment jsdom
/** 🧪️ The empty canvas hint in both languages, its names computed by dom-accessibility-api and its markup checked by axe-core. */

import { cleanup, fireEvent, render } from "@testing-library/react";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { afterEach, describe, expect, it } from "vitest";
import { SurfaceStartsContextV1 } from "../../../🈳️empty-state/🟦️.tsx";
import { GraphEmptyHint } from "../🟦️.tsx";
import labels from "../🗣️labels/🔣️.json";

afterEach(cleanup);

describe("empty graph hint", () => {
  it.each(["en", "de"] as const)("offers search and the example in %s", async (language) => {
    const calls: string[] = [];
    const view = render(
      <SurfaceStartsContextV1.Provider value={{ examples: [{ id: "demo", label: "Demo" }], loadExample: (id) => void calls.push(id) }}>
        <GraphEmptyHint language={language} onSearch={() => calls.push("search")} />
      </SurfaceStartsContextV1.Provider>,
    );
    const buttons = view.getAllByRole("button");
    expect(buttons.map((button) => computeAccessibleName(button))).toEqual([labels.search[language], labels.example[language]]);
    expect(computeAccessibleName(view.getByRole("group"))).toBe(labels.message[language]);
    buttons.forEach((button) => fireEvent.click(button));
    expect(calls).toEqual(["search", "demo"]);
    expect((await axe.run(view.container, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
  });

  it("offers only search without an example and lets the pointer through elsewhere", () => {
    const view = render(<GraphEmptyHint language="en" onSearch={() => {}} />);
    expect(view.getAllByRole("button").map((button) => button.textContent)).toEqual([labels.search.en]);
    expect(view.container.firstElementChild!.className).toContain("pointer-events-none");
  });
});

it("offers every example through the same expandable row as the other surfaces", () => {
  const calls: string[] = [];
  const view = render(<SurfaceStartsContextV1.Provider value={{
    examples: [{ id: "one", label: "First" }, { id: "two", label: "Second" }],
    loadExample: id => calls.push(id), openRecent: { label: "Recent", run: () => calls.push("recent") },
  }}>
    <GraphEmptyHint language="en" onSearch={() => calls.push("search")} />
  </SurfaceStartsContextV1.Provider>);
  fireEvent.click(view.getByRole("button", { name: labels.example.en }));
  expect(calls).toEqual([]);
  fireEvent.click(view.getByRole("button", { name: "Second" }));
  fireEvent.click(view.getByRole("button", { name: "Recent" }));
  expect(calls).toEqual(["two", "recent"]);
});
