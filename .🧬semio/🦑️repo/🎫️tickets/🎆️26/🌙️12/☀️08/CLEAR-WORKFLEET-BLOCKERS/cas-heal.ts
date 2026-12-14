import {homedir} from "node:os";
import {join} from "node:path";
import {casVolumeSizingRunV1,sizeCasVolumeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/📐️sizing/🟦️.ts";

const root=join(homedir(),".cache","semio","cas"),need=Number(process.argv[2]??1610612736),dryRun=process.argv.includes("--dry-run");
const outcome=await sizeCasVolumeV1(root,{run:casVolumeSizingRunV1,say:line=>console.log(line),signal:new AbortController().signal},{needFreeBytes:need,dryRun});
console.log(JSON.stringify(outcome));
