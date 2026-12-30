/** 🧭️ The Generation 2D journey suite alone: admitted with its matrix, every label resolves, every journey file registers both languages, and the affected selection names the changed journeys. */
import { expect, test } from "bun:test";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { admitMatrixLabelsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { productLabelCataloguesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { osDevJourneyTestsV1, readJourneySuiteV1, selectAffectedJourneysV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";

const path = "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json";
const workspace = findWorkspaceRoot(), { suite, matrix } = readJourneySuiteV1(workspace, path);

test("every label resolves in English and German", () => {
  for (const pair of Object.values(admitMatrixLabelsV1(matrix, productLabelCataloguesV1(workspace, suite.catalogues)))) expect(pair.en.length * pair.de.length).toBeGreaterThan(0);
});
test("every journey registers both languages", async () => {
  for (const journey of suite.journeys) {
    const names: string[] = [];
    await osDevJourneyTestsV1(path, journey.id, name => { names.push(name); });
    expect(names).toEqual([`generation2d ${journey.id} en`, `generation2d ${journey.id} de`]);
    expect(await Bun.file(`${workspace}/${journey.file}`).exists()).toBe(true);
  }
});
test("the Draw extension and the Flow preview host select their journeys", () => {
  const select = (changed: string) => selectAffectedJourneysV1(path, suite, matrix, [changed]).map(journey => journey.id);
  expect(select("✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs")).toEqual(["examples", "export", "build", "generate"]);
  expect(select("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs")).toEqual(["examples", "build", "generate"]);
});
