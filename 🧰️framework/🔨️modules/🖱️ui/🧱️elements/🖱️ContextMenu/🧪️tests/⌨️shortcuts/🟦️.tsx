// @vitest-environment jsdom
/** ⌨️ The visible and accessible shortcut describe the same item without changing ownership. */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ContextMenuController } from "../../🟦️.tsx";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
import fixture from "./🔣️.json";
afterEach(cleanup);
it("exposes leaf, submenu and checked child shortcuts without changing their actions", () => {
  const select = vi.fn(), close = vi.fn();
  const row = (value: typeof fixture.leaf) => ({ ...value, label: uiDataLabel(value.label) });
  const items = [{ ...row(fixture.leaf), onSelect: select }, { ...row(fixture.group), children: [{ ...row(fixture.child), checked: true, onSelect: select }] }];
  render(<ContextMenuController open position={{ x: 10, y: 10 }} items={items} onOpenChange={close} title={uiDataLabel("Actions")} />);
  const leaf = screen.getByRole("menuitem", { name: fixture.leaf.label });
  const group = screen.getByRole("menuitem", { name: fixture.group.label });
  expect(leaf.getAttribute("aria-keyshortcuts")).toBe(fixture.leaf.keyshortcuts);
  expect(group.getAttribute("aria-keyshortcuts")).toBe(fixture.group.keyshortcuts);
  expect(leaf.textContent).toContain(fixture.leaf.shortcut);
  if (group.getAttribute("aria-expanded") === "true") fireEvent.click(group);
  fireEvent.click(group);
  expect(select).not.toHaveBeenCalled();
  expect(group.getAttribute("aria-expanded")).toBe("true");
  const child = screen.getByRole("menuitemcheckbox", { name: fixture.child.label });
  expect(child.getAttribute("aria-keyshortcuts")).toBe(fixture.child.keyshortcuts);
  fireEvent.click(child);
  expect(select).toHaveBeenCalledTimes(1);
  expect(close).toHaveBeenCalledWith(false);
});
