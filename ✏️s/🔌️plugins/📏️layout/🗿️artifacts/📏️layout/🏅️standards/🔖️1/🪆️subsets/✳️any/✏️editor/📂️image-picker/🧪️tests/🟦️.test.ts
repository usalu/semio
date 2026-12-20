import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "../🔣️.json";
import schema from "../🧬️.json";

test("the declared original picker reaches the Layout import worker", () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const editor = readFileSync(new URL("../../🕹️layout-play-app/🦀️.rs", import.meta.url), "utf8");
  const adapter = readFileSync(new URL("../../🎞️reserved-import-job/🦀️.rs", import.meta.url), "utf8");
  expect(adapter.match(/LAYOUT_IMPORT_TOOL_ID:\s*&str\s*=\s*"([^"]+)"/)?.[1]).toBe(fixture.importAction);
  expect(editor).toContain("LayoutImagePickerFactory::new");
  expect(editor).toContain("LayoutImagePickerWork::default");
  const picker = editor.match(/fn build_original_picker_job\([\s\S]*?\n    \}/)?.[0];
  expect(picker).toContain("ArtifactReservedToolInput::OriginalPicker");
  expect(picker).toContain("admit_reserved_work::<EditorApp<Self>,LayoutImportJob>");
});
