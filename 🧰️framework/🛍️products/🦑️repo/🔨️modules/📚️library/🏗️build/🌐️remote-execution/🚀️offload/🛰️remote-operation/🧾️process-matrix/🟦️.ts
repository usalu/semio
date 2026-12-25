import schema from "./🔣️.json" with {type:"json"};
import sealedSchema from "./📋️sealed.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {verifyProcessConformanceV1} from "../../../../../../../../../../✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/conformance.ts";
import {remoteOperationProblemV1,type RemoteOperationRequestV1,type RemoteOperationResultV1} from "../📐️policy/🟦️.ts";

export const PROCESS_MATRIX_OPERATION_V1="dev process-matrix";
export const PROCESS_MATRIX_SIGNATURE_LABEL_V1="process-matrix-held-v1";
/** 🚪️ Routes an already-authorized logical matrix command through the workspace entry. */
export const processMatrixWorkspaceArgumentsV1=(argv:readonly string[]):readonly string[]=>Object.freeze([schema.workspaceEntry,...argv]);
export type ProcessMatrixWorkerInvocationV1=Readonly<{version:1;operation:typeof PROCESS_MATRIX_OPERATION_V1;nonce:string;worker:string;sourceDigest:string}>;
export type ProcessMatrixWorkerEvidenceV1=Readonly<{version:1;nonce:string;worker:"local";sourceDigest:string;runId:string;profileId:string;generation:string;bundleSha256:string;componentSha256:string;cases:readonly Readonly<{journey:string;locale:string;reportSha256:string}>[]}>;
export type ProcessMatrixWorkerSealedV1=Readonly<{version:1;invocation:ProcessMatrixWorkerInvocationV1;evidence:ProcessMatrixWorkerEvidenceV1;signature:string}>;

/** 🎯️ Admits only the exact retained Process matrix request and derives its closed local command. */
export function processMatrixWorkerInvocationV1(request:RemoteOperationRequestV1,worker:string):Readonly<{invocation:ProcessMatrixWorkerInvocationV1;argv:readonly string[]}>{
 if(remoteOperationProblemV1("Request",request)||request.operation.id!==PROCESS_MATRIX_OPERATION_V1||Object.keys(request.operation.arguments).length!==0||!request.retainedSource||request.nativeSource||request.overlay||request.target.kind==="worker"&&request.target.name!==worker)throw Error("Exact retained Process matrix operation required");
 const invocation:ProcessMatrixWorkerInvocationV1={version:1,operation:PROCESS_MATRIX_OPERATION_V1,nonce:request.nonce,worker,sourceDigest:request.retainedSource.digest};
 if(validateJsonSchemaSubset(schema.definitions.Invocation,invocation).length)throw Error("Closed Process matrix worker invocation required");
 return Object.freeze({invocation:Object.freeze(invocation),argv:Object.freeze(["dev","process-matrix","--source-cut="+invocation.sourceDigest])});
}

/** 📥️ Reads the local owner's complete terminal without treating it as a fleet signature. */
export function readProcessMatrixWorkerTerminalV1(invocation:ProcessMatrixWorkerInvocationV1,exitCode:number,stdout:string):ProcessMatrixWorkerEvidenceV1{
 if(validateJsonSchemaSubset(schema.definitions.Invocation,invocation).length||exitCode!==0||typeof stdout!=="string"||Buffer.byteLength(stdout)>1048576)throw Error("Successful bounded Process matrix terminal required");
 const candidates:unknown[]=[];for(const line of stdout.split(/\r?\n/u)){try{const value:unknown=JSON.parse(line);if(value&&typeof value==="object"&&!Array.isArray(value)&&(value as {kind?:unknown}).kind==="retained-process-matrix")candidates.push(value);}catch{}}
 if(candidates.length!==1||validateJsonSchemaSubset({$ref:"#/definitions/Terminal"},candidates[0],schema as never).length)throw Error("One closed Process matrix terminal required");
 const evidence=(candidates[0] as {evidence:ProcessMatrixWorkerEvidenceV1}).evidence;
 if(!verifyProcessConformanceV1(evidence,{nonce:evidence.nonce,worker:"local",sourceDigest:invocation.sourceDigest}))throw Error("Exact eight-case retained Process evidence required");
 return Object.freeze({...evidence,cases:Object.freeze(evidence.cases.map(row=>Object.freeze({...row})))});
}

/** 🔏️ Binds local evidence to the exact fleet request for a worker-owned signature. */
export function processMatrixWorkerSignatureTextV1(invocation:ProcessMatrixWorkerInvocationV1,evidence:ProcessMatrixWorkerEvidenceV1):string{
 if(validateJsonSchemaSubset(schema.definitions.Invocation,invocation).length||!verifyProcessConformanceV1(evidence,{nonce:evidence.nonce,worker:"local",sourceDigest:invocation.sourceDigest}))throw Error("Exact Process matrix signature data required");
 return JSON.stringify([invocation.operation,invocation.nonce,invocation.worker,invocation.sourceDigest,evidence]);
}

/** 🔐️ Reads a sealed result only when its operation, nonce, worker and cut match the issued request. */
export function readProcessMatrixWorkerSealedV1(value:unknown,expected:ProcessMatrixWorkerInvocationV1):ProcessMatrixWorkerSealedV1{
 if(validateJsonSchemaSubset(sealedSchema,value).length)throw Error("Closed sealed Process matrix result required");
 const sealed=value as ProcessMatrixWorkerSealedV1,actual=sealed.invocation;
 if(validateJsonSchemaSubset(schema.definitions.Invocation,expected).length||validateJsonSchemaSubset(schema.definitions.Invocation,actual).length||actual.operation!==expected.operation||actual.nonce!==expected.nonce||actual.worker!==expected.worker||actual.sourceDigest!==expected.sourceDigest)throw Error("Exact Process matrix worker request required");
 processMatrixWorkerSignatureTextV1(actual,sealed.evidence);return sealed;
}

/** 🪪️ Checks the complete sealed outcome using the caller's authenticated worker verifier. */
export async function verifyProcessMatrixWorkerOutcomeV1(request:RemoteOperationRequestV1,worker:string,result:RemoteOperationResultV1,verify:(origin:string,text:string,signature:string)=>Promise<boolean>):Promise<ProcessMatrixWorkerEvidenceV1>{
 const {invocation}=processMatrixWorkerInvocationV1(request,worker);
 if(typeof verify!=="function"||result.origin!==worker||result.operation!==PROCESS_MATRIX_OPERATION_V1||result.status!=="done"||result.exitCode!==0||result.fault!==undefined)throw Error("Successful exact Process matrix worker result required");
 const sealed=readProcessMatrixWorkerSealedV1(result.result,invocation),text=processMatrixWorkerSignatureTextV1(invocation,sealed.evidence);
 if(!await verify(worker,text,sealed.signature))throw Error("Process matrix worker signature differs");return sealed.evidence;
}
