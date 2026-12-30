/** 🎯️ The PNG action never mistakes its Reset button for Execute. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./harness-cases.json" with { type: "json" };
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";

test("🎯️ selects only the enabled PNG Execute control", () => {
  for (const row of cases.pngControls) {
    const document = new JSDOM("<!doctype html>").window.document;
    for (const data of row.buttons) {
      const button = document.createElement("button");
      button.id = data.id;
      if ("disabled" in data && data.disabled) button.disabled = true;
      if ("ariaDisabled" in data && data.ariaDisabled) button.setAttribute("aria-disabled", "true");
      document.body.append(button);
    }
    expect([...document.querySelectorAll(PNG_EXPORT_EXECUTE_SELECTOR)].map(element => element.id)).toEqual(row.expected);
  }
});
