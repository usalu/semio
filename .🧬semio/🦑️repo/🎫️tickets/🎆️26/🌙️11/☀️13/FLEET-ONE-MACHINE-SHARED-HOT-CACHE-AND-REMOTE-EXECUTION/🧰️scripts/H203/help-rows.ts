import {readFileSync,writeFileSync} from "node:fs";
import {readBuildHelpRequestV1,renderBuildHelpV1,type BuildHelpCatalogV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🟦️.ts";
const catalogPath=process.argv[2]!,out=process.argv[3]!,help=JSON.parse(readFileSync(catalogPath,"utf8")) as BuildHelpCatalogV1;
const entry=(name:string)=>name==="root"?[]:name.split(" "),rows=["root",...help.operations.flatMap(row=>[row.name,...(row.subcommands??[]).map(sub=>row.name+" "+sub.name)])];
const result:Record<string,Record<string,string[]>>={};
for(const language of help.languages){result[language]={};for(const row of rows)result[language]![row]=renderBuildHelpV1(help,readBuildHelpRequestV1(help,entry(row)),language).split("\n");}
writeFileSync(out,JSON.stringify(result));
