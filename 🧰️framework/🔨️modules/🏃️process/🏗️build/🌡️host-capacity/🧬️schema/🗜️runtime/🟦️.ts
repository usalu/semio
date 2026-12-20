/**
 * 🗜️ The compact runtime form of the host capacity schema: the ledger and agent-session cores embed this subset instead of the full schema, so both crates stay inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to it proves every definition equals its full source.
 * @see ../🔣️.json the full closed schema
 * @see ../../🎫️gate/🦀️.rs the embedding
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {definitionClosureV1,runtimeSubsetTextV1} from "../../../../../🧬️schema/🗜️runtime-subset/🟦️.ts";

export const CAPACITY_RUNTIME_ROOTS_V1=["Grant","GrantFormat","GrantProcessAttachment","Phase","Plan","Protocol","StatusReader","Waiter"] as const;
const here=dirname(fileURLToPath(import.meta.url));
export const CAPACITY_RUNTIME_SOURCE_V1=join(here,"..","🔣️.json");
export const CAPACITY_RUNTIME_FILE_V1=join(here,"🔣️.json");

/** 🗜️ Builds the subset from the full schema. */
export const capacityRuntimeSubsetV1=()=>({definitions:definitionClosureV1(JSON.parse(readFileSync(CAPACITY_RUNTIME_SOURCE_V1,"utf8")),CAPACITY_RUNTIME_ROOTS_V1)});
export const capacityRuntimeTextV1=()=>runtimeSubsetTextV1(capacityRuntimeSubsetV1());
if(import.meta.main) writeFileSync(CAPACITY_RUNTIME_FILE_V1,capacityRuntimeTextV1());
