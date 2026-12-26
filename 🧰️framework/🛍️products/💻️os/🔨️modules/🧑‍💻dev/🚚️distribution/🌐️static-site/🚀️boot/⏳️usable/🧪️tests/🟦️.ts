/** 🧪️ The shell readiness gate against shared cases. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { FAILED_ATTRIBUTE, FAILED_DETAIL_ATTRIBUTE, whenUsable } from "../🟦️.ts";
import cases from "../🧫️fixtures/🔣️.json";

for (const entry of cases) {
  test(entry.name, async () => {
    const root = new JSDOM().window.document.createElement("div");
    root.innerHTML = entry.before;
    const outcome = whenUsable(root, "[data-semio-os-ready]", 50).catch((error: { code: string }) => error.code);
    if (entry.change === "attribute") root.firstElementChild!.setAttribute("data-semio-os-ready", "");
    if (entry.change === "child") root.innerHTML = '<div data-semio-os-ready=""></div>';
    if (entry.change === "error") {
      root.setAttribute(FAILED_DETAIL_ATTRIBUTE, (entry as { detail: string }).detail);
      root.setAttribute(FAILED_ATTRIBUTE, "forms");
    }
    expect(await outcome).toBe(entry.outcome as "usable");
  });
}
