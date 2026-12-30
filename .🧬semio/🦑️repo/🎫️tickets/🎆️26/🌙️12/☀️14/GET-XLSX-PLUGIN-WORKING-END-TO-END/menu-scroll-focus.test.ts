import { afterEach, expect, it } from "vitest";
import { revealScrollFocus } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts";
import cases from "./menu-scroll-target-vectors.json";

afterEach(() => document.body.replaceChildren());

it.each(cases)("$name", ({ target, inside, start, end, initial, expected }) => {
  const view = document.createElement("div");
  const row = document.createElement("button");
  const other = document.createElement("button");
  document.body.append(view, other);
  (inside ? view : document.body).append(row);
  view.style.overflowY = "auto";
  Object.defineProperties(view, {
    clientWidth: { value: 100 }, scrollWidth: { value: 100 },
    clientHeight: { value: 100 }, scrollHeight: { value: 300 },
  });
  view.scrollTop = initial;
  view.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  row.getBoundingClientRect = () => new DOMRect(0, start, 20, end - start);
  if (target === "active") {
    row.focus();
    revealScrollFocus(view);
  } else {
    other.focus();
    revealScrollFocus(view, row);
  }
  expect(view.scrollTop).toBe(expected);
});
