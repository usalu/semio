import {writeFileSync} from "node:fs";
import {readBuildHelpRequestV1,renderBuildHelpV1,type BuildHelpCatalogV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🟦️.ts";
import catalog from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json" with {type:"json"};
const file=process.argv[2]!,help=catalog as BuildHelpCatalogV1,entry=(name:string)=>name==="root"?[]:name.split(" ");
const rows=["root",...help.operations.flatMap(row=>[row.name,...(row.subcommands??[]).map(sub=>row.name+" "+sub.name)])];
const snapshots=Object.fromEntries(help.languages.map(language=>[language,Object.fromEntries(rows.map(row=>[row,renderBuildHelpV1(help,readBuildHelpRequestV1(help,entry(row)),language).split("\n")]))]));
writeFileSync(file,JSON.stringify({version:1,snapshots},null,2)+"\n");
