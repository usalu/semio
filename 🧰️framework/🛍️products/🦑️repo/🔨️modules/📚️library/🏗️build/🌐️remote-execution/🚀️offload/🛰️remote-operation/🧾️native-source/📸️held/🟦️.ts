import {remoteOperationProblemV1,type RemoteNativeSourceRequestV1} from "../../📐️policy/🟦️.ts";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";

type SourceV1=RemoteNativeSourceRequestV1["source"];
const equal=(a:SourceV1,b:SourceV1)=>a.version===b.version&&a.algorithm===b.algorithm&&a.digest===b.digest&&a.files===b.files;

/** 📸️ Holds one issuer-matched native source selection through a local operation. */
export async function beginHeldNativeV1(input:Readonly<{request:RemoteNativeSourceRequestV1;actual:Readonly<{platform:string;arch:string}>;measure:()=>Promise<SourceV1>}>):Promise<Readonly<{before:SourceV1;finish:()=>Promise<SourceV1>}>>{
 const {request,actual,measure}=input;
 if(remoteOperationProblemV1("NativeSourceRequest",request)||actual.platform!==request.platform||actual.arch!==request.arch)throw refuseBuildV1("invalid","remote-execution.matching-native-issuer-and-runtime-required");
 const before=Object.freeze({...await measure()});if(!equal(before,request.source))throw refuseBuildV1("invalid","remote-execution.selected-native-source-differs-from-issuer");let finished=false;
 return Object.freeze({before,async finish(){if(finished)throw refuseBuildV1("failed","remote-execution.held-native-source-guard-already-finished");finished=true;const after=await measure();if(!equal(before,after))throw refuseBuildV1("failed","remote-execution.selected-native-source-changed");return after;}});
}
