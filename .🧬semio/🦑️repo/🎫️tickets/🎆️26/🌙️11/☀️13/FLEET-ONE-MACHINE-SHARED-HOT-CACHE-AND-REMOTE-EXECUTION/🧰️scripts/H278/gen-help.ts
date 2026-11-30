/** H278: renders the help snapshots exactly as the operations help test compares them (every command and subcommand, every language) from the catalogue next to this file and writes the fixture JSON given as the argument. Runs inside a proof overlay whose catalogue is the staged one. */
import {writeFileSync} from "node:fs";
import catalog from "./🔣️catalog.json" with {type:"json"};
import {readBuildHelpRequestV1,renderBuildHelpV1,type BuildHelpCatalogV1} from "./📖️help/🟦️.ts";
const help=catalog as BuildHelpCatalogV1,entry=(name:string)=>name==="root"?[]:name.split(" ");
const rows=["root",...help.operations.flatMap(row=>[row.name,...(row.subcommands??[]).map(sub=>row.name+" "+sub.name)])];
const snapshots:Record<string,Record<string,string[]>>={};
for(const language of help.languages){snapshots[language]={};for(const row of rows)snapshots[language]![row]=renderBuildHelpV1(help,readBuildHelpRequestV1(help,entry(row)),language).split("\n");}
writeFileSync(process.argv[2]!,JSON.stringify({version:1,snapshots},null,2)+"\n");
console.log("rows",rows.length,"languages",help.languages.join(","));
