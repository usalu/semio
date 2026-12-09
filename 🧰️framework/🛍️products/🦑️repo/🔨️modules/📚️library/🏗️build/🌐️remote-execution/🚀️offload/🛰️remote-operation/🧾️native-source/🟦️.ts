import {createHash} from "node:crypto";
import {snapshotReceiptSetV1,type SnapshotTerminalV1} from "../../../../📸️snapshot/🧾️terminal/🟦️.ts";
import {remoteOperationProblemV1,type RemoteNativeSourceRequestV1} from "../📐️policy/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

type HeldTerminalV1=Readonly<Pick<SnapshotTerminalV1,"version"|"token"|"snapshotDigest"|"resultSha256">&Partial<Pick<SnapshotTerminalV1,"receiptsDigest"|"receiptCount">>>;

/** 🧾️ The held source selection and parent verdict, not a complete compiler-read trace. */
export type RemoteNativeSourceEvidenceV1=Readonly<{version:1;source:RemoteNativeSourceRequestV1["source"];platform:RemoteNativeSourceRequestV1["platform"];arch:RemoteNativeSourceRequestV1["arch"];terminal:HeldTerminalV1}>;

/** 🔗️ Joins issuer expectation, both held-source observations, runtime facts and the exact successful snapshot terminal result. */
export function admitNativeSourceEvidenceV1(input:Readonly<{request:RemoteNativeSourceRequestV1;nonce:string;file:string;before:RemoteNativeSourceRequestV1["source"];after:RemoteNativeSourceRequestV1["source"];actual:Readonly<{platform:string;arch:string}>;terminal:HeldTerminalV1;result:string;status:number}>):RemoteNativeSourceEvidenceV1{
 const {request,nonce,file,before,after,actual,terminal,result,status}=input;
 if(remoteOperationProblemV1("NativeSourceRequest",request)||status!==0||terminal.token!==nonce||actual.platform!==request.platform||actual.arch!==request.arch)throw refuseBuildV1("invalid","remote-execution.matching-native-held-source-request-required");
 const equal=(left:typeof before,right:typeof before)=>left.version===right.version&&left.algorithm===right.algorithm&&left.digest===right.digest&&left.files===right.files;
 if(!equal(request.source,before)||!equal(before,after))throw refuseBuildV1("invalid","remote-execution.native-held-source-changed-or-differs-from");
 const digest=createHash("sha256").update(result).digest("hex"),document=JSON.parse(result);
 if(digest!==terminal.resultSha256||document?.status!=="passed"||!Array.isArray(document.files)||document.files.length!==1)throw refuseBuildV1("invalid","remote-execution.exact-successful-snapshot-result-required");
 const row=document.files[0];if(typeof file!=="string"||!file||row?.file!==file||row?.mode!=="cargo"||row.status!=="passed"||!Number.isSafeInteger(row.pass)||row.pass<=0||row.fail!==0||row.shared===true||row.ranOn!=null||row.unverified)throw refuseBuildV1("invalid","remote-execution.actual-local-cargo-test-required");
 if((terminal.receiptsDigest===undefined)!==(terminal.receiptCount===undefined))throw refuseBuildV1("invalid","remote-execution.complete-optional-receipt-set-required");
 if(terminal.receiptsDigest!==undefined){const set=snapshotReceiptSetV1({version:1,token:nonce},result);if(set.receiptCount!==terminal.receiptCount||set.receiptsDigest!==terminal.receiptsDigest)throw refuseBuildV1("invalid","remote-execution.exact-snapshot-receipt-set-required");}
 const evidence:RemoteNativeSourceEvidenceV1={version:1,source:before,platform:request.platform,arch:request.arch,terminal};
 if(remoteOperationProblemV1("NativeSourceEvidence",evidence))throw refuseBuildV1("invalid","remote-execution.closed-native-source-evidence-required");
 return Object.freeze(evidence);
}


/** 🔐️ Verifies the worker result against the issuer request and its original action token. */
export function verifyNativeSourceOutcomeV1(request:RemoteNativeSourceRequestV1,nonce:string,file:string,outcome:import("../📐️policy/🟦️.ts").RemoteOperationResultV1):RemoteNativeSourceEvidenceV1{
 const evidence=outcome.nativeSource;if(outcome.status!=="done"||outcome.exitCode!==0||!outcome.result||!evidence||remoteOperationProblemV1("NativeSourceEvidence",evidence))throw refuseBuildV1("invalid","remote-execution.successful-native-worker-evidence-required");
 return admitNativeSourceEvidenceV1({request,nonce,file,before:evidence.source,after:evidence.source,actual:{platform:evidence.platform,arch:evidence.arch},terminal:evidence.terminal,result:JSON.stringify(outcome.result,null,2),status:outcome.exitCode});
}
