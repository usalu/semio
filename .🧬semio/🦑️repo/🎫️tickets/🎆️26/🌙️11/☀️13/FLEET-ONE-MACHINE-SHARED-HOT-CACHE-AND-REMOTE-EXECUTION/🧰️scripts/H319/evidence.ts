import {readFileSync} from "node:fs";
const root=process.cwd(),m=await import(root+"/🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🖥️platforms/🟦️.ts");
for(const file of process.argv.slice(2)){const ev=m.processPlatformEvidenceV1(readFileSync(file,"utf8"));console.log(file.split("/").slice(-3).join("/"),JSON.stringify(ev));}
