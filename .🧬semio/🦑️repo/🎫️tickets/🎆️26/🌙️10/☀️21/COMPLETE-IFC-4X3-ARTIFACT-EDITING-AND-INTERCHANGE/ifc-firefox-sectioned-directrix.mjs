/** 🛣️ Verifies the authenticated indexed-section occurrence in stock Firefox. */
import {indexed,straightBaseline} from "./ifc-sectioned-directrix-fixture.ts";
import {checkRectangularSectioned} from "./ifc-firefox-rectangular-sectioned.mjs";

export async function checkIndexedSectioned(controls) {
  const source=indexed(await straightBaseline(),[2,4,1,3],"(IFCLINEINDEX((3,1)),IFCLINEINDEX((1,4,2)))");
  return checkRectangularSectioned(controls,source,"indexed-line-section.ifc");
}
