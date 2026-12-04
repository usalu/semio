import graphSchema from "../🧬️schema/🔣️.json" with{type:"json"};
import graphPinSchemaSource from "../../🧬️schema/📥️pin.json" with{type:"json"};
import type graphSnapshotPolicy from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🔣️policy.json";
import {REVISION_POLICY_V1,captureBoundedSourceRevisionV1,physicalSourceOriginV1,type PhysicalSourceModuleMetaV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {fileURLToPath} from "node:url";
/** 📌️ The schema of the pin (path and digest) a caller hands a loader: imported statically, so that it is one of the declared sources of the loader and never an undeclared physical read. */
export const graphPinSchemaV1=graphPinSchemaSource;

/** 📏️ The declared limits of the graph module; its schema file is their single source. */
export const GRAPH_LIMITS_V1=Object.freeze({...graphSchema.definitions.Limits.const});


/** 📍️ Locates the physical snapshot policy for execution and producer source identity. */
export const graphSnapshotPolicyUrlV1=()=>new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🔣️policy.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));
export const graphSnapshotPolicyV1:typeof graphSnapshotPolicy=Object.freeze(JSON.parse(captureBoundedSourceRevisionV1(fileURLToPath(graphSnapshotPolicyUrlV1()),REVISION_POLICY_V1.maximumTextBytes,true).text??""));
