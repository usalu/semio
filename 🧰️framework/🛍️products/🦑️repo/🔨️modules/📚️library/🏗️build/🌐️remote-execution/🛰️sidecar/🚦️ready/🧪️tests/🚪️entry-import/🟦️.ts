/** 🚪️ Contract: the readiness role, the sidecar and the sealed door entries import cleanly from the live tree. The imports are static, so the affected-tests gate of a landing selects this file for any change inside the closure of an entry, and a change that breaks the import of an entry (a schema definition its reader dereferences at import time, a missing export) is refused before the replica carries it to the fleet, where the role would run from sealed code until the live tree imports again.
 * @see ../../../../🚉️land/🧾️json-reach/🟦️.ts @see ../../🪂️sealed-fallback/🟦️.ts */
import {expect,test} from "bun:test";
import * as ready from "../../🟦️.ts";
import * as sidecar from "../../../🟦️.ts";
import * as door from "../../../../../🏛️sealed/🚪️entry/🟦️.ts";

test("the readiness role, the sidecar and the sealed door import cleanly and expose their entries",()=>{
 expect(typeof ready.runReady).toBe("function");
 expect(typeof ready.runReadyStageV1).toBe("function");
 expect(typeof sidecar.sidecarRestartPolicyV1).toBe("object");
 expect(typeof door.runCapturedBuildSourceV1).toBe("function");
 expect(door.sealedDoorRoleV1).toBe("--semio-role=door");
});
