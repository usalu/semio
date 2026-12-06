import {withLocalHubHostTaskV1,withRetainedLocalHubSourceV1,type LocalHubHostV1} from "../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {withPrivateReleaseDescriptorEmitterV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts";
import {issueDescriptorEmitterReleaseRequestV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";

/** 🔏️ Borrows a private release emitter inside the exact retained Host and source lifetime. */
export function withRetainedHubDescriptorEmitterV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,body:Parameters<typeof withPrivateReleaseDescriptorEmitterV1<T>>[5]):Promise<T>{
 return withRetainedLocalHubSourceV1(host,control,source=>withLocalHubHostTaskV1(host,control,async context=>{
  if(readNativeCallerAuthorityV1(context.invocation.capabilities).original.buildMode!=="release")throw Error("Actual release Hub caller required");
  const request=issueDescriptorEmitterReleaseRequestV1(context.invocation);
  return withPrivateReleaseDescriptorEmitterV1(context.workspace,context.invocation,context.control,source.root,request,body);
 }));
}
