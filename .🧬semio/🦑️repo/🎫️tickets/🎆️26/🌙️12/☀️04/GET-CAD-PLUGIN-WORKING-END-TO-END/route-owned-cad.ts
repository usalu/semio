import {readFileSync,writeFileSync} from "node:fs";
const path="🌎️hub/🧪️testing/🎛️run/🟦️.ts";
let source=readFileSync(path,"utf8");
const before='if(budget===null||!Number.isFinite(budget)||budget<=0)throw Error("Finite carried Hub test deadline required");const testPolicy:';
const after='if(budget===null||!Number.isFinite(budget)||budget<=0)throw Error("Finite carried Hub test deadline required");if(hubCadExecutionRouteV1(cadBudget.cadRoot)==="owned"){if(!("bun" in process.versions))throw Error("Owned CAD root requires the original Bun runtime");await dependencies.recheck();await withRequestedIssuedResourceControlV1(sink.control,cadBudget.testMs,async actual=>{const {runAuthenticatedCadRootV1}=await import("../../🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts");await runAuthenticatedCadRootV1(invocation,actual,"sqlite");});await dependencies.recheck();requireCadRootCompletionCountV1(1);process.stdout.write(CAD_ROOT_COMPLETION_MARKER_V1+"\\n");return;}const testPolicy:';
if(source.split(before).length!==2)throw Error("Unexpected Hub runner boundary");
writeFileSync(path,source.replace(before,after));
