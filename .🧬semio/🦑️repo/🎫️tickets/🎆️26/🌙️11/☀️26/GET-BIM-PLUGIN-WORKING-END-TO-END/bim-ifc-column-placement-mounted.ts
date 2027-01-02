import type { Driver } from "./bim-editor-driver.ts";
import { ifcColumnPlacementV1 } from "./bim-ifc-column-placement-fixture.ts";
import { verifyIfcColumnPlacementV1 } from "./bim-ifc-column-placement-model.ts";
import { readMountedIfcModelV1 } from "./bim-mounted-ifc-model.ts";

/** 🏗️ Opens the authored IFC through the mounted editor and verifies its native export. */
export async function ifcColumnPlacementMountedV1(driver: Driver) {
  return verifyIfcColumnPlacementV1(await readMountedIfcModelV1(driver, "ifc-column-placement.ifc", ifcColumnPlacementV1));
}
