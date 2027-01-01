import {expect, test} from "bun:test";
import {energyModel} from "./files.ts";
import {withOmittedEpjsonDoor, withOmittedIdfDoor, type EnergyPlusOpening} from "./energyplus-opening-fixture.ts";

const sourceLaw = energyModel("editor", "tests", "natural-file-law", "opening-receipt.json");
const law = (await Bun.file(sourceLaw).json()).energyPlus as EnergyPlusOpening;

test("the browser epJSON fixture retains the authored openings and adds the named unreadable door", async () => {
  const input = await Bun.file(energyModel("tests", "fixtures", "bestest-600", "model.epJSON")).text();
  const base = JSON.parse(input);
  const added = JSON.parse(withOmittedEpjsonDoor(input, law));
  const { [law.omittedName]: omitted, ...retained } = added["FenestrationSurface:Detailed"];
  expect(retained).toEqual(base["FenestrationSurface:Detailed"]);
  expect(omitted).toEqual({
    ...retained[law.epjsonOpening], surface_type: "Door", construction_name: law.missingConstruction,
  });
  expect(added["BuildingSurface:Detailed"][law.epjsonHost]).toBeDefined();
  expect(added.Construction[law.missingConstruction]).toBeUndefined();
});

test("the browser IDF fixture appends exactly one named unreadable door", async () => {
  const input = await Bun.file(energyModel("io", "export", "idf", "tests", "1ZoneUncontrolled.idf")).text();
  const amended = withOmittedIdfDoor(input, law);
  expect(amended.slice(0, input.length)).toBe(input);
  const fields = amended.slice(input.length).trim().replace(/;$/u, "").split(",");
  expect(fields).toEqual([
    "FenestrationSurface:Detailed", law.omittedName, "Door", law.missingConstruction, law.idfHost,
    "", "0.5", "", "1", "4", ...law.ring.flat().map(String),
  ]);
});
