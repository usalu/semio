import {createHash} from "node:crypto";
import {checkoutSnapshotOfV1} from "../../../../../🏗️build/📸️checkout-snapshot/🟦️.ts";
import {decodeCargoProvenanceV1,CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1} from "../../🟦️.ts";
import {completedCargoClosureRosterV1,readCompletedCargoOriginV1,type CompletedCargoOriginV1,type CompletedCargoClosureRowV1} from "../📋️inventory/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schemaDocument from "../🧬️schema/🔣️.json" with { type: "json" };
import sourceSchema from "../../../../📤️publication/📥️sources/🧬️schema/🔣️.json" with { type: "json" };
import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
const schema=structuredClone(schemaDocument),maximumBytes=sourceSchema.properties.maximumRetainedCompilationBytes.const,maximumFiles=sourceSchema.properties.maximumFiles.const,maximumIndexBytes=sourceSchema.properties.maximumRetainedIndexBytes.const;
export interface CompletedCargoRetainedIndexV1{readonly version:1;readonly origin:CompletedCargoOriginV1;readonly receipt:Readonly<{path:"receipt.json";sha256:string;bytes:number}>;readonly rows:readonly CompletedCargoClosureRowV1[];readonly files:readonly Readonly<{source:string;path:string;sha256:string;bytes:number}>[]}

function isRetainedCargoWorkspaceV1(origin:string,workspace:string):boolean{
 return origin===workspace||checkoutSnapshotOfV1(origin,workspace)||Boolean(process.env.SEMIO_LAND_CACHE)&&checkoutSnapshotOfV1(origin,workspace,{...process.env,SEMIO_LAND_CACHE:undefined});
}

/** 📋️ Validates complete retained compilation DATA; the caller must separately retain its genuine artifact reader. */
export function readCompletedCargoRetainedIndexV1(indexBytes:Uint8Array,receiptBytes:Uint8Array,workspace:string,mode:"prototype"|"release"):CompletedCargoRetainedIndexV1{
 if(indexBytes.byteLength>maximumIndexBytes||receiptBytes.byteLength>CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1||receiptBytes.byteLength>maximumBytes-indexBytes.byteLength)throw refuseNativeBuildV1("invalid","receipt.finite-retained-compiler-packet-bytes-required");const raw:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(indexBytes));if(validateJsonSchemaSubset(schema.definitions.Index,raw,schema).length)throw Error("Closed exact retained compiler packet index required");const index=raw as CompletedCargoRetainedIndexV1,origin=readCompletedCargoOriginV1(index.origin);if(!isRetainedCargoWorkspaceV1(origin.workspace,workspace)||origin.mode!==mode||index.receipt.bytes!==receiptBytes.byteLength||index.receipt.sha256!==createHash("sha256").update(receiptBytes).digest("hex"))throw Error("Actual retained compiler origin or unchanged receipt differs");const record=decodeCargoProvenanceV1(new TextDecoder("utf-8",{fatal:true}).decode(receiptBytes)),rows=completedCargoClosureRosterV1(record,origin);if(JSON.stringify(rows)!==JSON.stringify(index.rows)||index.files.length>maximumFiles-2)throw Error("Complete actual compiler roster required");const expected=new Map(rows.filter(row=>row.kind==="file").map(row=>[row.path,row.sha256])),sources=new Set<string>(),blobs=new Map<string,number>();let total=indexBytes.byteLength+receiptBytes.byteLength;for(const row of index.files){if(sources.has(row.source)||expected.get(row.source)!==row.sha256||row.path!=="blobs/"+row.sha256||row.bytes>maximumBytes)throw Error("Exact retained compiler inventory mapping required");sources.add(row.source);const previous=blobs.get(row.path);if(previous!==undefined&&previous!==row.bytes)throw Error("Contradictory retained compiler blob extent");if(previous===undefined){if(row.bytes>maximumBytes-total)throw Error("Finite complete retained compiler extent required");total+=row.bytes;blobs.set(row.path,row.bytes);}}if(sources.size!==expected.size||blobs.size+2>maximumFiles)throw Error("Retained compiler inventory is incomplete");return Object.freeze({...index,origin,receipt:Object.freeze({...index.receipt}),rows:Object.freeze(rows),files:Object.freeze(index.files.map(row=>Object.freeze({...row})))});
}

/** 🧭️ Validates the complete packet before classifying its workspace, without exposing foreign provenance. */
export function inspectCompletedCargoRetainedWorkspaceV1(indexBytes:Uint8Array,receiptBytes:Uint8Array,workspace:string,mode:"prototype"|"release"):Readonly<{kind:"matching"|"foreign"}>{
 if(indexBytes.byteLength>maximumIndexBytes||receiptBytes.byteLength>CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1||receiptBytes.byteLength>maximumBytes-indexBytes.byteLength)throw refuseNativeBuildV1("invalid","receipt.finite-retained-compiler-packet-bytes-required");
 const raw:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(indexBytes)),origin=readCompletedCargoOriginV1(raw!==null&&typeof raw==="object"?(raw as {origin?:unknown}).origin:undefined);
 readCompletedCargoRetainedIndexV1(indexBytes,receiptBytes,origin.workspace,mode);
 return Object.freeze({kind:isRetainedCargoWorkspaceV1(origin.workspace,workspace)?"matching":"foreign"});
}
