import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeImageCommitmentAdmitV1,nativeImageCommitmentCeilingV1,nativeImageCommitmentRequestCostBytesV1,nativeImageCommitmentReserveBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeImageShardCapBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeImageSparseAdmissionBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {repositoryHostFloorBytesV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {LANE_PLACEMENT_POLICY_V1,laneProjectedMinimumBytesV1} from "../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts";
import policy from "../../../../../🔣️policy.json" with {type:"json"};
import schema from "./📐️sizing.schema.json" with {type:"json"};

type InputV1=Readonly<{version:1;worker:string;hostCapacityBytes:number;hostFreeBytes:number;allocatedBytes:number;committedBytes:number;lanes:readonly Readonly<{id:string;minimumFreeBytes:number;projectedBytes:number}>[]}>;
export type DarwinCompilerSizingDecisionV1=Readonly<{version:1;kind:"candidate"|"host-short"|"cap-short"|"commitment-short";worker:string;requiredBytes:number;hostFloorBytes:number;hostRequiredBytes:number;imageCapBytes:number;commitmentCeilingBytes:number;commitmentRequestBytes:number;growth:"not-guaranteed"}>;

/** 🛡️ Keeps the stricter authored repository and image-commitment host floor. */
export function darwinCompilerHostFloorBytesV1(volumeBytes:number):number{if(!Number.isSafeInteger(volumeBytes)||volumeBytes<=0)throw Error("Exact host volume size required");return Math.max(repositoryHostFloorBytesV1(volumeBytes),nativeImageCommitmentReserveBytesV1(volumeBytes));}

/** 📐️ Plans one host's quoted compiler lanes without issuing storage or promising later growth. */
export function planDarwinCompilerBackingV1(value:unknown):DarwinCompilerSizingDecisionV1{
 if(validateJsonSchemaSubset(schema.definitions.Input,value,schema).length)throw Error("Closed per-worker compiler sizing observation required");
 const input=value as InputV1;
 if(input.hostFreeBytes>input.hostCapacityBytes||input.allocatedBytes>input.hostCapacityBytes-input.hostFreeBytes||new Set(input.lanes.map(lane=>lane.id)).size!==input.lanes.length)throw Error("Distinct compiler lanes and consistent host facts required");
 const lanePolicy=LANE_PLACEMENT_POLICY_V1,unit=1048576,workspace=policy.storage.strictStorage.maximumWorkspaceBytes;
 const lanes=input.lanes.reduce((sum,lane)=>sum+Math.max(lanePolicy.minimumBirthBytes,laneProjectedMinimumBytesV1(lane,lanePolicy)!),0);
 const requiredBytes=Math.ceil((workspace+lanes+lanePolicy.fit.containerOverheadBytes+unit)/unit)*unit;
 const imageCapBytes=nativeImageShardCapBytesV1("darwin"),hostFloorBytes=darwinCompilerHostFloorBytesV1(input.hostCapacityBytes);
 const hostRequiredBytes=hostFloorBytes+nativeImageSparseAdmissionBytesV1(requiredBytes);
 const commitmentCeilingBytes=nativeImageCommitmentCeilingV1({hostCapacityBytes:input.hostCapacityBytes,hostFreeBytes:input.hostFreeBytes,allocatedBytes:input.allocatedBytes}),commitmentRequestBytes=nativeImageCommitmentRequestCostBytesV1(requiredBytes);
 const kind=requiredBytes>imageCapBytes?"cap-short":input.hostFreeBytes<hostRequiredBytes?"host-short":!nativeImageCommitmentAdmitV1({ceilingBytes:commitmentCeilingBytes,committedBytes:input.committedBytes,requestBytes:commitmentRequestBytes}).admitted?"commitment-short":"candidate";
 const result:DarwinCompilerSizingDecisionV1=Object.freeze({version:1,kind,worker:input.worker,requiredBytes,hostFloorBytes,hostRequiredBytes,imageCapBytes,commitmentCeilingBytes,commitmentRequestBytes,growth:"not-guaranteed"});
 if(validateJsonSchemaSubset(schema.definitions.Decision,result,schema).length)throw Error("Closed compiler sizing decision required");return result;
}
