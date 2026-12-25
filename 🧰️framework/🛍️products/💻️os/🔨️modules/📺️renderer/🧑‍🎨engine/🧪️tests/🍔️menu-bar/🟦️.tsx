/** 🍔️ The shell's menu bar: menubar roles, the keyboard moves between menus, rows carry the keys in force and the device remembers hiding it. */
import { createShellScope, formatKeybindingShortcut, ShellScopeProvider } from "@semio-tech/ui-react";
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort, menuBarV1 } from "@semio-tech/framework";
import { createElement as h } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { compactMenuRows, menuBarRows, menuBarStep, ShellMenuBar } from "../../🧱️elements/🍔️MenuBar/🟦️.tsx";
import { menuBarVisible, subscribeMenuBarVisibility, toggleMenuBar } from "../../🧱️elements/🍔️MenuBar/👁️visibility/🟦️.ts";
import type { UISearchItem } from "../../🧱️elements/🔎️ShellSearch/🟦️.tsx";

const item = (id: string, category: string, onSelect: () => void = () => {}): UISearchItem => ({ id, label: id, menu: { category }, onSelect });
const items = [item("undo", "history"), item("open", "open"), item("group", "selection"), { id: "spawn", label: "spawn", onSelect: () => {} }];

const bar = (locale: "en" | "de") => h(ShellScopeProvider, { scope: createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale }), children: h(ShellMenuBar, { items, app: null, locale, terminology: "native" }) });

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 20));
});

describe("shell menu bar", () => {
  it("renders one menubar of the filled menus in the shell language", () => {
    for (const [locale, names] of [["en", ["File", "Edit"]], ["de", ["Datei", "Bearbeiten"]]] as const) {
      render(bar(locale));
      expect(screen.getByRole("menubar")).toBeTruthy();
      expect(screen.getAllByRole("menuitem").map((button) => button.textContent)).toEqual(names);
      expect(screen.getAllByRole("menuitem").map((button) => button.getAttribute("aria-haspopup"))).toEqual(["menu", "menu"]);
      cleanup();
    }
  });

  it("keeps one tab stop, moves with arrows and enters with F10", () => {
    render(bar("en"));
    const [file, edit] = screen.getAllByRole("menuitem");
    expect([file!.tabIndex, edit!.tabIndex]).toEqual([0, -1]);
    fireEvent.keyDown(window, { key: "F10" });
    expect(document.activeElement).toBe(file);
    fireEvent.keyDown(file!, { key: "ArrowRight" });
    expect(document.activeElement).toBe(edit);
    fireEvent.keyDown(edit!, { key: "ArrowDown" });
    expect(edit!.getAttribute("aria-expanded")).toBe("true");
    fireEvent.keyDown(window, { key: "ArrowRight" });
    expect(file!.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(file!);
    expect(file!.getAttribute("aria-expanded")).toBe("false");
  });

  it("keeps open left panels off the navbar's start for as long as it stands there", () => {
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    const root = document.createElement("div");
    scope.rootRef.current = root;
    const view = render(h(ShellScopeProvider, { scope, children: h(ShellMenuBar, { items, app: null, locale: "en", terminology: "native" }) }));
    expect(root.style.getPropertyValue("--navbar-leading-band")).toBe("0px");
    view.unmount();
    expect(root.style.getPropertyValue("--navbar-leading-band")).toBe("");
  });

  it("folds into one menu button with a submenu per menu on narrow and mobile layouts", () => {
    const view = render(h(ShellScopeProvider, { scope: createShellScope({ storage: createMemoryStoragePort(), initialLocale: "de" }), children: h(ShellMenuBar, { items, app: null, locale: "de", terminology: "native", mobile: true }) }));
    expect(view.container.querySelector("[role='menubar']")).toBeNull();
    const button = screen.getByRole("button", { name: "Menü" });
    expect([button.getAttribute("aria-haspopup"), button.getAttribute("aria-expanded")]).toEqual(["menu", "false"]);
    fireEvent.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    const menus = menuBarV1(items.flatMap((entry) => (entry.menu ? [{ id: entry.id, category: entry.menu.category }] : [])));
    const rows = compactMenuRows(menus, "de", new Map(items.map((entry) => [entry.id, entry])), new Map());
    expect(rows.map((row) => [row.id, row.children!.map((child) => child.id)])).toEqual([["menu-bar.file", ["open"]], ["menu-bar.edit", ["undo", "menu-bar.edit.separator.1", "group"]]]);
  });

  it("steps like a menubar", () => {
    expect([menuBarStep("ArrowRight", 2, 3), menuBarStep("ArrowLeft", 0, 3), menuBarStep("Home", 2, 3), menuBarStep("End", 0, 3), menuBarStep("a", 0, 3)]).toEqual([0, 2, 0, 2, null]);
  });

  it("separates sections and shows the keys of the entry", () => {
    const select = vi.fn();
    const entries = new Map<string, UISearchItem>([
      ["undo", { id: "undo", label: "Undo", menu: { category: "history", shortcut: "mod+z" }, onSelect: select }],
      ["group", { id: "group", label: "Group", menu: { category: "selection", controlId: "group" }, onSelect: () => {} }],
    ]);
    const edit = menuBarV1([{ id: "undo", category: "history" }, { id: "group", category: "selection" }])[0]!;
    const rows = menuBarRows(edit, entries, new Map([["group", "mod+g"]]));
    expect(rows.map((row) => [row.id, row.separator ?? false, row.shortcut])).toEqual([["undo", false, formatKeybindingShortcut("mod+z")], ["menu-bar.edit.separator.1", true, undefined], ["group", false, formatKeybindingShortcut("mod+g")]]);
    expect(rows.map((row) => row.shortcut ?? "").join(" "), "keys a person can read, not the declared binding").not.toMatch(/mod|\+shift/u);
    rows[0]!.onSelect!(new Event("select"));
    expect(select).toHaveBeenCalledTimes(1);
  });

  it("is shown until hidden, per device storage", () => {
    const storage = createMemoryStoragePort();
    const seen = vi.fn();
    const stop = subscribeMenuBarVisibility(seen);
    expect(menuBarVisible(storage)).toBe(true);
    toggleMenuBar(storage);
    expect([menuBarVisible(storage), seen.mock.calls.length]).toEqual([false, 1]);
    toggleMenuBar(storage);
    expect(menuBarVisible(storage)).toBe(true);
    stop();
  });
});
