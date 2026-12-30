import {afterEach, expect, test} from "bun:test";
import {JSDOM} from "jsdom";
import {ellipsisLabelV1} from "../🟦️.ts";
import cases from "./🔣️.json";

const dom = new JSDOM();
afterEach(() => dom.window.document.body.replaceChildren());

test.each(cases)("shows one ellipsis for %s", (source, expected) => {
  const label = dom.window.document.createElement("button");
  label.textContent = ellipsisLabelV1(source!);
  dom.window.document.body.append(label);
  expect(label.textContent).toBe(expected);
  expect(ellipsisLabelV1(label.textContent)).toBe(expected);
});
