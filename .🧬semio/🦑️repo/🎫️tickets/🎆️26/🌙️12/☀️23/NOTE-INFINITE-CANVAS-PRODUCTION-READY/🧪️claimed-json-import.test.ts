import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "./🧫️claimed-json-import.json";

const editor = "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = readFileSync(editor + "/📤️claimed-json/🦀️.rs", "utf8");
const commands = readFileSync(editor + "/🎼️command-enum/🦀️.rs", "utf8");
const producer = readFileSync(editor + "/🧵️retained/🦀️.rs", "utf8");

test("claimed JSON resolves the editor command and retains its exact capability", () => {
  expect(source).toContain("use " + fixture.canonical + ";");
  expect(source).not.toContain("super::command_enum::NoteCommand");
  expect(source.match(/(?:&NoteCommand|NoteCommand::SaveDownload)/g)?.length).toBe(fixture.references);
  const guards = source.match(/NoteCommand::SaveDownload\(value\) if value\.format=="json"&&value\.scope=="note"/g) ?? [];
  expect(guards).toHaveLength(fixture.guards);
  expect(source).toContain('fn uses_claimed_download(&self)->bool{true}');
  expect(source).toContain('fn tool_id(&self)->&\'static str{"' + fixture.tool + '"}');
  expect(commands).toContain('"' + fixture.tool + '" as "save-download" => save_download::SaveDownload');
  expect(producer).toMatch(/#\[cfg\(test\)\][\s\S]*?fn build_claimed_for_test[\s\S]*?super::claimed_json::NoteJsonWork::new\(\)/);
});
