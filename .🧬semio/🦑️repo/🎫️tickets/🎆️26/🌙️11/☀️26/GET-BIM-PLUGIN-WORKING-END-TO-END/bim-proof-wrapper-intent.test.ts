import {test,expect} from "bun:test";
import {bimCombinedScheduleIntentV1} from "./bim-final-source.ts";
import {ifcColumnPlacementProofV1} from "./bim-ifc-column-placement-proof.ts";
import {ifcSlabPlacementProofV1} from "./bim-ifc-slab-placement-proof.ts";
import {sectionPaginationProofV1} from "./bim-section-pagination-proof.ts";
import {ifcWallBodyProofV1} from "./bim-ifc-wall-body-proof.ts";
import {ifcBeamBodyProofV1} from "./bim-ifc-beam-body-proof.ts";
import {ifcOpeningBodyProofV1} from "./bim-ifc-opening-body-proof.ts";
import {ifcRoofBodyProofV1} from "./bim-ifc-roof-body-proof.ts";
import {ifcLturnProofV1} from "./bim-ifc-lturn-proof.ts";
import {ifcStoreyProofV1} from "./bim-ifc-storey-proof.ts";
const cases=[ifcColumnPlacementProofV1,ifcSlabPlacementProofV1,sectionPaginationProofV1,ifcWallBodyProofV1,ifcBeamBodyProofV1,ifcOpeningBodyProofV1,ifcRoofBodyProofV1,ifcLturnProofV1,ifcStoreyProofV1];
for(const proof of cases)test(proof.name+" forwards intent and fails closed on missing candidate",async()=>{
 const args=["a".repeat(64),"b".repeat(64),new AbortController().signal] as const;
 await expect(proof(...args,{sourceIntent:"unknown"} as never)).rejects.toThrow("Invalid BIM source intent");
 await expect(proof(...args,{sourceIntent:bimCombinedScheduleIntentV1})).rejects.toThrow("requires an existing sealed candidate build receipt");
 await expect(proof(...args)).rejects.toThrow("requires an existing sealed candidate build receipt");
});
