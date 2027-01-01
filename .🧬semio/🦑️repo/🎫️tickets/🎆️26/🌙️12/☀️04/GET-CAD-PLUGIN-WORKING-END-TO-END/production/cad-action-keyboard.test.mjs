import { expect, test } from "bun:test";
import { getByRole, queryAllByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";
import fixture from "./cad-action-keyboard.instances.json" with { type: "json" };
import { optionLabels, searchPlacement } from "./cad-action-keyboard.mjs";

test("the ordinary Search driver reads label text without shortcut and detail chrome", () => {
  const { document } = new JSDOM("<main></main>").window;
  for (const { positive, negative, passes } of fixture.searchCases) {
    const listWith = labels => {
      document.body.innerHTML = '<div role="listbox"></div>';
      const list = getByRole(document.body, "listbox");
      for (const label of labels) {
        const row = document.createElement("div");
        row.setAttribute("role", "option");
        row.innerHTML = '<span class="truncate"></span><kbd aria-hidden="true">⌘L</kbd><span aria-hidden="true">Other</span>';
        row.firstElementChild.textContent = label;
        list.append(row);
      }
      const hidden = document.createElement("div");
      hidden.setAttribute("role", "option");
      hidden.hidden = true;
      hidden.innerHTML = "<span>Line</span>";
      list.append(hidden);
      expect(optionLabels(list)).toEqual(queryAllByRole(list, "option").map(row => row.firstElementChild.textContent));
      return optionLabels(list);
    };
    expect(searchPlacement(listWith(positive), listWith(negative), fixture)).toBe(passes);
  }
});
