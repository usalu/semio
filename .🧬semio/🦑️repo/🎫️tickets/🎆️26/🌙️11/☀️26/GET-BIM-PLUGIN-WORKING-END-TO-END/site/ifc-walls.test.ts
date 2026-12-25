import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import cases from "./ifc-walls.cases.json";
import { placed, readHouse, unplaced } from "./ifc-walls.mjs";

const near = (actual: number[], wanted: number[]) => actual.forEach((value, index) => expect(value).toBeCloseTo(wanted[index]!, 6));

for (const row of cases) test(row.name, () => {
  const house = readHouse(row.file.join("\n")), building = house.buildings["bldg-1"]!, wall = house.walls["wall-1"]!;
  expect(house.siteElevation).toBeCloseTo(row.siteElevation, 6);
  near([building.origin.x, building.origin.y, building.rotation, building.elevation], [...row.building.origin, row.building.rotation, row.building.elevation]);
  expect(house.storeys[wall.storey]!.elevation).toBeCloseTo(row.storeyElevation, 6);
  wall.axis!.forEach((point: number[], index: number) => near(point, row.axis[index]!));
  near(unplaced(building, placed(building, row.axis[0]!)), row.axis[0]!);
});

const exported = join(homedir(), ".frz/site-1223e/shots/e4/en/house.ifc");
test.skipIf(!existsSync(exported))("the Demo House exported by the published site", () => {
  const house = readHouse(readFileSync(exported, "utf8"));
  expect(house.siteElevation).toBe(100);
  expect(Object.fromEntries(Object.entries(house.walls).map(([id, wall]: [string, any]) => [id, wall.axis.flat().map((value: number) => value + 0)]))).toEqual({ "w-east": [8, 0, 8, 6], "w-north": [8, 6, 0, 6], "w-south": [0, 0, 8, 0], "w-west": [0, 6, 0, 0], "wall-authorin-0": [-3, 0, 1, 0] });
});
