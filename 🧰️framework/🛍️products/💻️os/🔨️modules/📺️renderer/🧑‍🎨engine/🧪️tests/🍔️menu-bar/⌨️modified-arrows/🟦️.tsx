// @vitest-environment jsdom
/** ⌨️ Modified arrows belong to assistive technology and other shortcut owners. */
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { afterEach, expect, it } from "vitest";
import { ShellMenuBar } from "../../../🧱️elements/🍔️MenuBar/🟦️.tsx";
import fixture from "./🔣️.json";

afterEach(cleanup);
const items = [{ id: "open", label: "Open", menu: { category: "open" }, onSelect: () => {} }, { id: "undo", label: "Undo", menu: { category: "history" }, onSelect: () => {} }];
for (const modifiers of fixture.cases) for (const opened of [false, true]) it(`preserves ${JSON.stringify(modifiers)} with menu open=${opened}`, () => {
  render(<ShellScopeProvider scope={createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" })}><ShellMenuBar items={items} app={null} locale="en" terminology="native" /></ShellScopeProvider>);
  const file = screen.getByRole("menuitem", { name: "File" }), edit = screen.getByRole("menuitem", { name: "Edit" });
  file.focus();
  if (opened) fireEvent.keyDown(file, { key: "ArrowDown" });
  const target = opened ? screen.getByRole("menu") : file;
  expect(fireEvent.keyDown(target, { key: "ArrowRight", ...modifiers })).toBe(true);
  expect(file.getAttribute("aria-expanded")).toBe(opened ? "true" : "false");
  expect(edit.getAttribute("aria-expanded")).toBe("false");
  if (!opened) expect(document.activeElement).toBe(file);
});
