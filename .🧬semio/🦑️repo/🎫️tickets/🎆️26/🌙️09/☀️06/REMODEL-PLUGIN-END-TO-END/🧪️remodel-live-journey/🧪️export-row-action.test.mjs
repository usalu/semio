import { afterAll, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { getByRole } from "@testing-library/dom";
import { exportRowActionV1 } from "./📜️export-row-action.mjs";
import cases from "./🧫️export-row-action.json" with { type: "json" };

const dom = new JSDOM();
afterAll(() => dom.window.close());

test("the canonical accessible action is unique within each localized export format row", () => {
  for (const { locale, action, nonaction, wrongLocale } of cases) {
    const row = dom.window.document.createElement("section");
    const make = label => {
      const button = dom.window.document.createElement("button");
      button.setAttribute("aria-label", label);
      row.append(button);
      return button;
    };
    make(nonaction);
    const correct = make(action);
    make(wrongLocale);
    expect(exportRowActionV1({ getByRole: (role, options) => getByRole(row, role, options) }, locale)).toBe(correct);
  }
});
