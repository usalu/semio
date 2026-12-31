import * as React from "react";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import Ajv from "ajv";
import { Command, CommandInput, CommandItem, CommandList } from "./🟦️.tsx";
import fixture from "./scroll.json";

afterEach(cleanup);

it("reveals the selected option while keyboard focus stays in the input", async () => {
  expect(new Ajv().validate({ type: "object", required: ["viewport", "itemTop", "itemBottom", "expectedScroll"], properties: { viewport: { type: "number" }, itemTop: { type: "number" }, itemBottom: { type: "number" }, expectedScroll: { type: "number" } } }, fixture)).toBe(true);
  const view = render(<Command shouldFilter={false}><CommandInput aria-label="Commands" /><CommandList><CommandItem value="first">First</CommandItem><CommandItem value="last">Last</CommandItem></CommandList></Command>);
  const input = view.getByRole("combobox") as HTMLInputElement;
  const list = view.getByRole("listbox");
  const last = view.getByRole("option", { name: "Last" });
  Object.defineProperties(list, { clientWidth: { value: 100 }, clientHeight: { value: fixture.viewport }, scrollWidth: { value: 100 }, scrollHeight: { value: 200 } });
  list.style.overflowY = "auto";
  list.getBoundingClientRect = () => ({ left: 0, top: 0, right: 100, bottom: fixture.viewport, width: 100, height: fixture.viewport, x: 0, y: 0, toJSON: () => ({}) });
  last.getBoundingClientRect = () => ({ left: 0, top: fixture.itemTop, right: 100, bottom: fixture.itemBottom, width: 100, height: fixture.itemBottom - fixture.itemTop, x: 0, y: fixture.itemTop, toJSON: () => ({}) });
  input.focus();
  fireEvent.keyDown(input, { key: "End" });
  await waitFor(() => expect(input.getAttribute("aria-activedescendant")).toBe(last.id));
  expect(document.activeElement).toBe(input);
  expect(list.scrollTop).toBe(fixture.expectedScroll);
});
