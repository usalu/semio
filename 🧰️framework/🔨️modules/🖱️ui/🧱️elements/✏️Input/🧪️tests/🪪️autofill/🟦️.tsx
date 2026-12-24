/** 🪪️ Contact questions keep their autofill token through focus; every other input stays off (oracle: the DOM `autocomplete` attribute after the page's focus sweeper). */
import { act, render } from "@testing-library/react";
import { expect, it } from "vitest";
import fixture from "./🔣️.json";
import { applyUiFormControlBrowserDefaults } from "../../../../🔨️modules/📝️form-control-presentation/🟦️.ts";
import { InputView } from "../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx";

it.each(fixture.cases)("$kind carries $token", ({ kind, token }) => {
  const record = { id: 2, key: "contact", accessibility: { label: "Contact" }, component: { type: "input", kind, value: "" } };
  const context = { controls: { surface: () => "test", disabled: () => false, value: () => undefined, subscribe: () => () => undefined, read: () => undefined, dispatch: () => undefined } };
  const view = render(<InputView record={record as never} context={context as never} />);
  const input = view.container.querySelector("input")!;
  const sweep = (event: Event) => applyUiFormControlBrowserDefaults(event.target as HTMLInputElement);
  document.addEventListener("focusin", sweep, true);
  act(() => input.focus());
  document.removeEventListener("focusin", sweep, true);
  expect(input.getAttribute("autocomplete")).toBe(token);
  expect(input.hasAttribute("data-1p-ignore")).toBe(token === "off");
});
