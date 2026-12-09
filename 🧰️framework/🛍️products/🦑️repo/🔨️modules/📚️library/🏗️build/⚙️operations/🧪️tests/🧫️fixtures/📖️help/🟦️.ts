/**
 * 📸️ The language-agnostic help snapshot of every command and subcommand in every catalogue language, rendered from the authored catalogue.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test `🧪️tests/📸️help-snapshot` proves the checked-in file equals this output.
 * @see ../../../🔣️catalog.json the authored catalogue
 */
import {writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import catalog from "../../../🔣️catalog.json" with {type:"json"};
import {readBuildHelpRequestV1,renderBuildHelpV1,type BuildHelpCatalogV1} from "../../../📖️help/🟦️.ts";

export const HELP_SNAPSHOT_FILE_V1=join(dirname(fileURLToPath(import.meta.url)),"🔣️.json");

/** 📸️ The snapshot document as text: one row per command and subcommand, in catalogue order, per language. */
export const helpSnapshotTextV1=():string=>{
 const help=catalog as BuildHelpCatalogV1,rows=["root",...help.operations.flatMap(row=>[row.name,...(row.subcommands??[]).map(sub=>row.name+" "+sub.name)])];
 const snapshots=Object.fromEntries(help.languages.map(language=>[language,Object.fromEntries(rows.map(row=>[row,renderBuildHelpV1(help,readBuildHelpRequestV1(help,row==="root"?[]:row.split(" ")),language).split("\n")]))]));
 return `${JSON.stringify({version:1,snapshots},null,2)}\n`;
};
if(import.meta.main) writeFileSync(HELP_SNAPSHOT_FILE_V1,helpSnapshotTextV1());
