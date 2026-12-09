/**
 * 🗜️ The compact runtime form of the operation catalogue: the same document without layout whitespace, which the native help and build crates embed so they stay inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test next to it proves the parsed documents are equal.
 * @see ../🔣️catalog.json the authored catalogue
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const here=dirname(fileURLToPath(import.meta.url));
export const CATALOGUE_RUNTIME_SOURCE_V1=join(here,"..","🔣️catalog.json");
export const CATALOGUE_RUNTIME_FILE_V1=join(here,"🔣️.json");

/** 🗜️ The catalogue as one compact line. */
export const catalogueRuntimeTextV1=()=>`${JSON.stringify(JSON.parse(readFileSync(CATALOGUE_RUNTIME_SOURCE_V1,"utf8")))}\n`;
if(import.meta.main) writeFileSync(CATALOGUE_RUNTIME_FILE_V1,catalogueRuntimeTextV1());
