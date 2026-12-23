import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import fixture from "./🧯️evaluation-failure.json";

const terminology = readFileSync(new URL("../../../../🗣️terminology/🦀️.rs", import.meta.url), "utf8");
const native = (key: string, locale: string) => new RegExp(`\\b${key}: native_en "([^"]*)", native_de "([^"]*)"`).exec(terminology)![locale === "en" ? 1 : 2];

test("the refusal the evaluation returned is visible text behind a localized lead", () => {
  for (const locale of ["en", "de"] as const) {
    const expected = fixture[locale];
    const { window } = new JSDOM("<ul></ul>");
    for (const [key, text] of [["mesh_output_error", fixture.message], ["status_error", fixture.message], ["value_field", String(fixture.preview.value)]]) {
      const row = window.document.createElement("li");
      row.textContent = `${native(key, locale)}: ${text}`;
      window.document.querySelector("ul")!.append(row);
    }
    expect([...window.document.querySelectorAll("li")].map((row) => row.textContent)).toEqual([expected.inspector, expected.graph, expected.value]);
    window.close();
  }
});
