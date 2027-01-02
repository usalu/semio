import type {Driver} from "./bim-editor-driver.ts";
import {readMountedIfcModelV1} from "./bim-mounted-ifc-model.ts";
import {ifcRoofBodyFixtureV1} from "./bim-ifc-roof-body-fixture.ts";
import {verifyIfcRoofBodyV1} from "./bim-ifc-roof-body-model.ts";

/** 📥 Opens the physical IFC in the mounted editor and verifies its native export. */
export async function ifcRoofBodyMountedV1(driver:Driver) {
  if(Bun.SHA256.hash(ifcRoofBodyFixtureV1,"hex")!=="bbf5a17b9971fc9e193017221ec9567115c1667b2e3b3700e8370dd0bb0d596a")throw new Error("IFC roof fixture changed");
  return verifyIfcRoofBodyV1(await readMountedIfcModelV1(driver,"ifc-flat-roof.ifc",ifcRoofBodyFixtureV1));
}
