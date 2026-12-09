/** 📐️ Vitest adapter for the shared authenticated CAD root scenario. */
import {describe,it} from "vitest";
import {receiveScriptProcessInvocation} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {HUB_CAD_ROOT_TEST_MILLISECONDS_V1} from "../../../🧪️testing/🎛️run/📏️budget/🟦️.ts";
import {CAD_ROOT_COMPLETION_MARKER_V1} from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";
import {runAuthenticatedCadRootV1} from "./🏃️scenario.ts";

describe.skipIf(process.env.HUB_E2E!=="1"||process.env.HUB_CAD_ROOT_E2E!=="1")("authenticated CAD root",()=>{
 it("creates a CAD root and opens the same genesis for two independent authors",async()=>{
  if(process.env.HUB_E2E_BACKEND!=="sqlite")throw Error("CAD root gate requires its isolated sqlite backend");
  await receiveScriptProcessInvocation(process.env,invocation=>runAuthenticatedCadRootV1(invocation,scriptCompilerAdmissionControlV1(invocation,"hub:cad-root-e2e",0),"sqlite"));
  console.log(CAD_ROOT_COMPLETION_MARKER_V1);
 },HUB_CAD_ROOT_TEST_MILLISECONDS_V1);
});
