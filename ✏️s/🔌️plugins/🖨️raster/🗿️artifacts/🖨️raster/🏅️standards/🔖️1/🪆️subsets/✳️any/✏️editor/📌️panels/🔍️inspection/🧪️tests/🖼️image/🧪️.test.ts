/** 🖼️ The image panel keeps the document-wide settings reachable while layers are selected: its neutral case is judged by
 * Ajv and held against the Rust sources that declare, mount and label the tab. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import fixture from "../🧫️fixtures/🎛️selection/image-panel.json";

const editor = resolve(import.meta.dir, "../../../..");
const source = (path: string): string => readFileSync(resolve(editor, path), "utf8");
const panel = source("📌️panels/🔍️inspection/🦀️.rs");

test("🖼️ ajv admits the neutral image panel case in both languages", () => {
  const word = { type: "string", minLength: 1 };
  const keys = { type: "array", items: word, minItems: 1, uniqueItems: true };
  const validate = new Ajv2020().compile({
    type: "object",
    additionalProperties: false,
    required: ["tab", "body", "label", "sections", "controls", "commands", "selectedLayers"],
    properties: {
      tab: word,
      body: word,
      label: { type: "object", required: ["en", "de"], additionalProperties: false, properties: { en: word, de: word } },
      sections: { type: "array", minItems: 4, maxItems: 4, items: { type: "object", required: ["key", "label", "en", "de"], additionalProperties: false, properties: { key: word, label: word, en: word, de: word } } },
      controls: keys,
      commands: keys,
      selectedLayers: { type: "array", items: { type: "integer", minimum: 0 }, contains: { type: "integer", minimum: 1 }, uniqueItems: true },
    },
  });
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

test("🖼️ the tab is declared, registered and rendered", () => {
  expect(panel).toContain(`RASTER_PLAY_IMAGE_TAB_ID: &str = "${fixture.tab}"`);
  expect(panel).toContain(`RASTER_PLAY_BODY_IMAGE: &str = "${fixture.body}"`);
  expect(panel).toContain(`LocalizedLabel::native("${fixture.label.en}", "${fixture.label.de}")`);
  expect(source("🔌️app-assembly/🦀️.rs")).toContain(".panel_tab_def(crate::panels::inspection::image_definition())");
  expect(source("🖥️app/🦀️.rs")).toContain("RASTER_PLAY_BODY_IMAGE => crate::panels::inspection::render_image(");
});

test("🖼️ only the image panel builds the document sections", () => {
  const image = panel.slice(panel.indexOf("pub fn render_image("));
  const inspector = panel.slice(panel.indexOf("pub fn render("), panel.indexOf("pub const RASTER_PLAY_BODY_IMAGE"));
  for (const build of ["size::render(", "view_aids::render("]) {
    expect(image).toContain(build);
    expect(inspector).not.toContain(build);
  }
  const terminology = source("🗣️terminology/🦀️.rs");
  for (const section of fixture.sections) {
    expect(image).toContain(`("${section.key}", labels.${section.label},`);
    expect(terminology).toContain(`${section.label}: native_en "${section.en}", native_de "${section.de}"`);
  }
});
