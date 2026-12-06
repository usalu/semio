/** 📖 Re-renders the help snapshots of the rows this ticket changed (root, fleet, fleet schedule) in every language. */
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const operations=join(process.argv[2]!,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations");
const {renderBuildHelpV1,readBuildHelpRequestV1}=await import(join(operations,"📖️help/🟦️.ts"));
const catalog=JSON.parse(readFileSync(join(operations,"🔣️catalog.json"),"utf8")),file=join(operations,"🧪️tests/🧫️fixtures/📖️help/🔣️.json"),snapshots=JSON.parse(readFileSync(file,"utf8"));
for(const language of catalog.languages)for(const row of ["root","fleet","fleet schedule"]){
 const lines=renderBuildHelpV1(catalog,readBuildHelpRequestV1(catalog,row==="root"?[]:row.split(" ")),language).split("\n");
 const before=JSON.stringify(snapshots.snapshots[language][row]);snapshots.snapshots[language][row]=lines;
 console.log(language,row,before===JSON.stringify(lines)?"unchanged":"updated");
}
writeFileSync(file,JSON.stringify(snapshots,null,2)+"\n");
