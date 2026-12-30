/** 🪞️ Runs the checks a landing kept, on workers, and records the comparison: `bun <this> <record.json> <cache-directory>` from the checkout root. */
import {} from "node:fs";
import {readLandPolicyV1} from "../🟦️.ts";
import {landShadowRunsV1,landShadowSettleV1,landShadowVerdictV1,type LandShadowRecordV1,type LandShadowRowV1} from "./🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";

const [path,cacheDirectory]=process.argv.slice(2),record=JSON.parse(landLiveTextV1(path!)) as LandShadowRecordV1,rows:LandShadowRowV1[]=[];
for(const run of landShadowRunsV1(record,readLandPolicyV1().gates.suiteLaw.tests)){
 const child=Bun.spawn(["repo",...run.args],{stdout:"pipe",stderr:"pipe"}),[out,problems,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 rows.push({check:run.check,verdict:landShadowVerdictV1(code,out+problems)});
 console.log(rows.at(-1)!.verdict+" "+run.check);
 landShadowSettleV1(cacheDirectory!,record,rows);
}
landShadowSettleV1(cacheDirectory!,record,rows);
