import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import cases from "./browser-harness-controls.json";

const preload = readFileSync(new URL("./actions-preload.js", import.meta.url), "utf8");

for (const row of cases) test(row.command, async () => {
  const { window } = new JSDOM("", { runScripts: "outside-only" });
  const { document } = window;
  window.URL.createObjectURL = () => "blob:test";
  Object.defineProperty(window.HTMLElement.prototype, "innerText", { get() { return this.textContent; } });
  window.eval(`(${preload})`)();
  const harness = window.__h;
  harness.wait = async () => {};
  harness.lastForm = row.command;
  const wrapper = document.createElement("div");
  wrapper.dataset.slot = "tree-section-wrapper";
  const heading = document.createElement("div");
  heading.dataset.slot = "tree-section-row";
  heading.append(`${row.title}\n`);
  const execute = document.createElement("button");
  execute.textContent = row.execute;
  let executed = false;
  execute.onclick = () => { executed = true; };
  heading.append(execute);
  wrapper.append(heading);
  const selected = {};
  for (const [field, values] of Object.entries(row.controls)) {
    const control = document.createElement("button");
    control.id = field;
    control.setAttribute("role", "combobox");
    control.setAttribute("aria-controls", `${field}-options`);
    const list = document.createElement("div");
    list.id = `${field}-options`;
    list.setAttribute("role", "listbox");
    const close = () => { control.setAttribute("aria-expanded", "false"); list.remove(); };
    for (const value of values) {
      const option = document.createElement("button");
      option.setAttribute("role", "option");
      option.textContent = value;
      option.onclick = () => { selected[field] = value; close(); };
      list.append(option);
    }
    control.onclick = () => {
      if (list.isConnected) close();
      else { control.setAttribute("aria-expanded", "true"); document.body.append(list); }
    };
    wrapper.append(control);
  }
  document.body.append(wrapper, document.createTextNode(row.steps));
  try {
    for (const choice of row.inputs) await harness.pick(choice);
    expect(selected).toEqual(row.selected);
    expect(harness.steps()).toEqual({ k: 0, n: 0, vol: row.volume });
    await harness.exec();
    expect(executed).toBe(true);
  } finally {
    window.close();
  }
});
