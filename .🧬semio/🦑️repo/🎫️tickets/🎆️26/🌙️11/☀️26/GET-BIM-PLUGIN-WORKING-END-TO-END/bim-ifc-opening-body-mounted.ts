import type {Driver} from "./bim-editor-driver.ts";
import {readMountedIfcModelV1} from "./bim-mounted-ifc-model.ts";
import {ifcOpeningBodyFixtureV1} from "./bim-ifc-opening-body-fixture.ts";
import {verifyIfcOpeningBodyV1} from "./bim-ifc-opening-body-model.ts";

/** 📥 Opens the physical IFC in the mounted editor and verifies its native export. */
export async function ifcOpeningBodyMountedV1(driver:Driver) {
  if(Bun.SHA256.hash(ifcOpeningBodyFixtureV1,"hex")!=="f14e228ab5f25aa5b26fd24c02f12fc5f3f6aa6c7c84e4b22ee8a654e2d07baf")throw new Error("IFC opening fixture changed");
  return verifyIfcOpeningBodyV1(await readMountedIfcModelV1(driver,"ifc-offset-void.ifc",ifcOpeningBodyFixtureV1));
}
