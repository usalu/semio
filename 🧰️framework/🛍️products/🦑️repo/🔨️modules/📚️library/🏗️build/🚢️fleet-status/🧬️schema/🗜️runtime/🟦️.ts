/**
 * 🗜️ The compact runtime form of the fleet status schema: the Rust core embeds this subset instead of the full schemas, so the crate stays inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to it proves every value equals its full source.
 * @see ../🔣️.json the full closed schema
 * @see ../../🗣️text/🦀️.rs the embedding
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

export const FLEET_RUNTIME_DEFINITIONS_V1=["Policy","Messages","NativeReplicaViewPolicy","NativeReplicaViewRequest","NativeReplicaViewIdentity","NativeReplicaLagPolicy","NativeBacklogReadPolicy","ReplicaStatusRecord","ReplicaStatusRefusal","ReplicaCutPolicy","ReplicaCutRefusal","ReplicaCutRecord","NativeReplicaTailPolicy","NativeReplicaTailPosition","NativeReplicaTailRequest","NativeReplicaGapRequest","NativeReplicaHeadPolicy","NativeReplicaHeadRequest","NativeRatesReadPolicy"] as const;
const here=dirname(fileURLToPath(import.meta.url));
export const FLEET_RUNTIME_SOURCES_V1={
 schema:join(here,"..","🔣️.json"),
 standing:join(here,"../../../../../../../../🔨️modules/🏃️process/🔒️leases/📈️standing/🧬️schema/🔣️.json"),
 metrics:join(here,"../../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json"),
 cas:join(here,"../../../🗄️cas/🧬️schema/🔣️.json"),
};
export const FLEET_RUNTIME_FILE_V1=join(here,"🔣️.json");
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));

/** 🗜️ Builds the subset from the full sources. */
export const fleetRuntimeSubsetV1=()=>{
 const [schema,standing,metrics,cas]=[FLEET_RUNTIME_SOURCES_V1.schema,FLEET_RUNTIME_SOURCES_V1.standing,FLEET_RUNTIME_SOURCES_V1.metrics,FLEET_RUNTIME_SOURCES_V1.cas].map(read);
 return {
  schema:{definitions:Object.fromEntries(FLEET_RUNTIME_DEFINITIONS_V1.map(name=>[name,schema.definitions[name]]))},
  standing:{definitions:{Policy:{const:{eta:standing.definitions.Policy.const.eta}}}},
  metrics:{metrics:metrics.metrics.map((row:{id:string;label:unknown})=>({id:row.id,label:row.label}))},
  cas:{definitions:{Admission:{const:{marginBasisPoints:cas.definitions.Admission.const.marginBasisPoints}}}},
 };
};
export const fleetRuntimeTextV1=()=>`${JSON.stringify(fleetRuntimeSubsetV1())}\n`;
if(import.meta.main) writeFileSync(FLEET_RUNTIME_FILE_V1,fleetRuntimeTextV1());
