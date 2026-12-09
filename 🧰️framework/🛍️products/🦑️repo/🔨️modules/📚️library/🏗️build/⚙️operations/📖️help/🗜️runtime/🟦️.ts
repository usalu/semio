/**
 * 🗜️ The compact help form of the operation catalogue: only the fields the native help renderer reads, without layout whitespace.
 * The cli build script embeds it instead of the full runtime form, so the help catalogue crate stays inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to it proves every kept field equals the authored one.
 * @see ../../🔣️catalog.json the authored catalogue
 * @see ../../../../../../⌨️cli/🧭️repo-cli/📖️help/🏭️catalogue/🦀️.rs the reader
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

export const HELP_OPERATION_FIELDS_V1=["name","synopsis","flags","examples","summary","subcommands","notes"] as const;
const here=dirname(fileURLToPath(import.meta.url));
export const HELP_RUNTIME_SOURCE_V1=join(here,"..","..","🔣️catalog.json");
export const HELP_RUNTIME_FILE_V1=join(here,"🔣️.json");

/** 🗜️ The authored catalogue reduced to what help renders: every operation keeps only its help fields. */
export const helpRuntimeSubsetV1=(catalogue:{operations:Record<string,unknown>[]}&Record<string,unknown>)=>({...catalogue,operations:catalogue.operations.map(operation=>Object.fromEntries(HELP_OPERATION_FIELDS_V1.filter(field=>field in operation).map(field=>[field,operation[field]])))});
export const helpRuntimeTextV1=()=>`${JSON.stringify(helpRuntimeSubsetV1(JSON.parse(readFileSync(HELP_RUNTIME_SOURCE_V1,"utf8"))))}\n`;
if(import.meta.main) writeFileSync(HELP_RUNTIME_FILE_V1,helpRuntimeTextV1());
