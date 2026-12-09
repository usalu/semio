import {selectedNativeSourceV1} from "../🎯️selection/🟦️.ts";
import {remoteOperationProblemV1,type RemoteNativeSourceRequestV1} from "../../📐️policy/🟦️.ts";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";

type Selection=Parameters<typeof selectedNativeSourceV1>[0];

/** 🎟️ Issues a portable selection while its caller retains the held root and manifest lease through the action. */
export async function withIssuedNativeSourceV1<T>(input:Selection&Readonly<{platform:RemoteNativeSourceRequestV1["platform"];arch:RemoteNativeSourceRequestV1["arch"]}>,action:(request:RemoteNativeSourceRequestV1)=>Promise<T>,ports:Readonly<{measure?:(input:Selection)=>RemoteNativeSourceRequestV1["source"]}>={}):Promise<T>{
 const measure=ports.measure??selectedNativeSourceV1,before=Object.freeze({...measure(input)}),request:RemoteNativeSourceRequestV1=Object.freeze({version:1,source:before,platform:input.platform,arch:input.arch});
 if(remoteOperationProblemV1("NativeSourceRequest",request))throw refuseBuildV1("invalid","remote-execution.closed-native-source-issuer-required");
 const result=await action(request),after=measure(input);
 if(before.version!==after.version||before.algorithm!==after.algorithm||before.digest!==after.digest||before.files!==after.files)throw refuseBuildV1("failed","remote-execution.issuer-held-native-source-changed");
 return result;
}
