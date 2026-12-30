import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./harness-cases.json";

const harness = (buttons: { id: string; visible: boolean }[] = []) => {
  const window = new JSDOM("<!doctype html>", { runScripts: "outside-only" }).window as any;
  for (const row of buttons) {
    const button = window.document.createElement("button");
    button.id = row.id;
    button.textContent = "Execute";
    button.getClientRects = () => row.visible ? [{}] : [];
    window.document.body.append(button);
  }
  window.URL.createObjectURL = () => "blob:x";
  window.URL.revokeObjectURL = () => {};
  window.eval(readFileSync(new URL("acceptance-harness.js", import.meta.url), "utf8"));
  window.__h.fixtureWindow = window;
  return window.__h;
};

test("an export finds its own visible Execute after unrelated forms", () => {
  for (const row of cases.exportButtons) expect(harness(row.buttons).exportButton(row.format)?.id ?? null).toBe(row.expected);
});

test("the File menu is opened only when it is closed", async () => {
  for (const row of cases.menuStates) {
    const H = harness(), document = H.fixtureWindow.document;
    document.body.innerHTML = '<div role="menubar"><button aria-expanded="false">File</button></div><div role="menu"><button role="menuitem">Export PNG</button></div>';
    const parent = document.querySelector('[role="menubar"] button'), item = document.querySelector('[role="menuitem"]');
    parent.setAttribute("aria-expanded", String(row.initiallyOpen));
    parent.getClientRects = () => [{}];
    item.getClientRects = () => parent.getAttribute("aria-expanded") === "true" ? [{}] : [];
    let toggles = 0, selected = 0;
    parent.onclick = () => { toggles++; parent.setAttribute("aria-expanded", String(parent.getAttribute("aria-expanded") !== "true")); };
    item.onclick = () => { selected++; };
    expect(await H.menu("File", "Export PNG")).toBe("ok");
    expect(toggles).toBe(row.expectedClicks);
    expect(selected).toBe(1);
  }
});

test("a menu entry is found through its number, shortcut and description", () => {
  const H = harness();
  for (const row of cases.menu) expect(H.entryIs(row.entry, row.item)).toBe(row.matches);
});

test("an export answers with its own format, not with a late earlier one", () => {
  const H = harness();
  for (const row of cases.exports) {
    const files = [...(row.late ? [[row.late]] : []), [row.answer]];
    expect(H.exported(files, 0, row.format)?.[0]).toBe(row.answer);
    if (row.late) expect(H.exported([[row.late]], 0, row.format)).toBeUndefined();
  }
});
