import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import laws from "./captured-weather-open.fixture.json";
const read = (file: string) => readFileSync(new URL("../../../../../../../" + file, import.meta.url), "utf8");

test("the selected archived station opens by kept identity", () => {
  const oracle = new Database(":memory:");
  try {
    const route = oracle.prepare("SELECT CASE WHEN NOT $linked THEN NULL WHEN $captured THEN 'os.open-kept-document' ELSE 'os.open-artifact' END AS action, ($linked AND NOT $captured) AS follow");
    for (const item of laws) expect(route.get({$linked: Number(item.linked), $captured: Number(item.captured)})).toEqual({action:item.action, follow:Number(item.follow)});
    const binding = read("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🌦️epw-binding/🦀️.rs").split("pub fn open_emit")[1]!.split("//#region")[0]!;
    expect(binding).toContain('action_id: "os.open-kept-document".into()');
    expect(binding).toContain('action_id: "os.open-artifact".into()');
    const reducer = read("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🦀️.rs");
    expect(reducer.split("EnergyModelEditorCommand::OpenWeatherFile =>")[1]!.split("EnergyModelEditorCommand::ExportModel")[0]).toContain("doc.snapshot.selected_portable_weather().is_some()");
  } finally { oracle.close(); }
});
