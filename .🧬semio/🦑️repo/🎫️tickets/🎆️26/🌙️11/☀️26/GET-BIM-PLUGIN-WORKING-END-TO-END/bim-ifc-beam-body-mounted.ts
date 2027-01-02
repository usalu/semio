import type {Driver} from "./bim-editor-driver.ts";
import {readMountedIfcModelV1} from "./bim-mounted-ifc-model.ts";
import {ifcBeamBodyFixtureV1} from "./bim-ifc-beam-body-fixture.ts";
import {verifyIfcBeamBodyV1} from "./bim-ifc-beam-body-model.ts";

/** 📥 Opens the physical IFC in the mounted editor and verifies its native export. */
export async function ifcBeamBodyMountedV1(driver:Driver) {
  if(Bun.SHA256.hash(ifcBeamBodyFixtureV1,"hex")!=="74ee7326ce28f296c22dcbecdcfd2af70b359e3f88dbcf5f7b34f12d283aaca3")throw new Error("IFC beam fixture changed");
  return verifyIfcBeamBodyV1(await readMountedIfcModelV1(driver,"ifc-horizontal-beam.ifc",ifcBeamBodyFixtureV1));
}
