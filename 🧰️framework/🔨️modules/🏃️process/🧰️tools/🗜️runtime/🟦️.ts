/**
 * 🗜️ The compact runtime form of the tool registry: its size, SHA-256 and tool ids, which the native test-file planner embeds instead of the full registry so its crate stays inside the source gate.
 * The planner proves the live registry is the one it was built with by comparing the digest.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to it proves every value equals the full registry.
 * @see ../🔣️.json the full registry
 */
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const here=dirname(fileURLToPath(import.meta.url));
export const TOOLS_RUNTIME_SOURCE_V1=join(here,"..","🔣️.json");
export const TOOLS_RUNTIME_FILE_V1=join(here,"🔣️.json");

/** 🗜️ Builds the subset from the full registry. */
export const toolsRuntimeSubsetV1=()=>{
 const bytes=readFileSync(TOOLS_RUNTIME_SOURCE_V1);
 return {bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex"),tools:JSON.parse(bytes.toString("utf8")).tools.map((tool:{id:string})=>tool.id)};
};
export const toolsRuntimeTextV1=()=>`${JSON.stringify(toolsRuntimeSubsetV1())}\n`;
if(import.meta.main) writeFileSync(TOOLS_RUNTIME_FILE_V1,toolsRuntimeTextV1());
