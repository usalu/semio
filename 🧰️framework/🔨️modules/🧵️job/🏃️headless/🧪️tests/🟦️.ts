// ⛽️ Independent oracle: a step can admit a job only when its fuel covers the whole return-table birth chain.
import { expect, test } from "bun:test";
import fixture from "./🧫️step-fuel/🔣️.json";

const birth = fixture.tableBirthStages.reduce((sum, stage) => sum + stage, 0);

test("headless step fuel refusals match the fixture", () => {
  for (const row of fixture.cases) expect({ id: row.id, refused: row.stepFuel < birth }).toEqual({ id: row.id, refused: row.refusal !== null });
});
