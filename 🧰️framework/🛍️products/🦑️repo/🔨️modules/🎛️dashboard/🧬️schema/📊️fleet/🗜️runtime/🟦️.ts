/**
 * 🗜️ The compact runtime form of the fleet dashboard schema: the four definitions the Rust model reads, which the dashboard fleet crate embeds instead of the full schema so it stays inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to the dashboard fleet model proves every definition equals its full source.
 * @see ../🔣️.json the full closed schema
 * @see ../../../📊️fleet/📐️model/🦀️.rs the embedding
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

export const FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1=["Groups","Overview","Policy","Ranges"] as const;
const here=dirname(fileURLToPath(import.meta.url));
export const FLEET_DASHBOARD_RUNTIME_SOURCE_V1=join(here,"..","🔣️.json");
export const FLEET_DASHBOARD_RUNTIME_FILE_V1=join(here,"🔣️.json");

/** 🗜️ Builds the subset from the full schema. */
export const fleetDashboardRuntimeSubsetV1=()=>{
 const schema=JSON.parse(readFileSync(FLEET_DASHBOARD_RUNTIME_SOURCE_V1,"utf8"));
 return {definitions:Object.fromEntries(FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1.map(name=>[name,schema.definitions[name]]))};
};
export const fleetDashboardRuntimeTextV1=()=>`${JSON.stringify(fleetDashboardRuntimeSubsetV1())}\n`;
if(import.meta.main) writeFileSync(FLEET_DASHBOARD_RUNTIME_FILE_V1,fleetDashboardRuntimeTextV1());
