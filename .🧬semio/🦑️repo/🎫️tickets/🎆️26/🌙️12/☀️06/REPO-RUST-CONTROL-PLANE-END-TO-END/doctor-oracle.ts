import {writeFileSync} from "node:fs";
import {analyzeDoctorV1,buildDoctorReportV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧮️analysis/🟦️.ts";
import {formatDoctorReportV1,formatDoctorReportInV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🖨️report/🟦️.ts";
import {commandLabelV1,commandRelevantV1,redactCommandV1,clipResourceV1,DOCTOR_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🟦️.ts";
import {doctorArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/⌨️command/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧪️tests/🧫️fixtures/🔣️.json";
const cases=(fixture.cases as any[]).map(item=>{
 const facts=item.facts,analysis=analyzeDoctorV1(facts),report=buildDoctorReportV1(facts,analysis,item.repairs??[]);
 return {name:item.name,report:JSON.stringify(report,null,2),en:formatDoctorReportInV1("en",report),both:formatDoctorReportV1(report,["en","de"])};
});
const commands=["bun /x/script.ts repo test --token abc","/usr/bin/node --cwd /a /b/script.mjs doctor","repo build","TOKEN=abc cargo build","curl -H 'Authorization: Bearer abcdefghijkl' x","cmd --password=hunter2 --api-key  k1 --other","MY_SECRET_KEY=zz ls","x".repeat(130),"/opt/bin/bun --smol run foo.ts","script.ts relay","cargo test -p x","bash -c repo","hdiutil attach /a/b.dmg","repo doctor --json","repo dev mcp stdio"];
const strings=commands.map(command=>({command,label:commandLabelV1(command),redacted:redactCommandV1(command),relevant:commandRelevantV1(command,DOCTOR_POLICY_V1.processes.patterns.map(p=>new RegExp(p,"u")),DOCTOR_POLICY_V1.processes.exclude.map(p=>new RegExp(p,"u")))}));
const argv=[[],["--json"],["--only=leases,tools"],["--only","host"],["--fix","--dry-run"],["--dry-run"],["--only=doctor"],["--only=nope"],["--json","--json"],["--bogus"],["--lang"],["--build-routes","--json"],["--build-routes","--fix"],["--strict","--facts","--lang=de"]].map(args=>{try{const a=doctorArgumentsV1(args);return {args,ok:{json:a.json,fix:a.fix,dryRun:a.dryRun,strict:a.strict,facts:a.facts,buildRoutes:a.buildRoutes??false,only:a.only?[...a.only]:null,language:a.language??null}};}catch(error){return {args,error:(error as Error).message};}});
const clips=["short","x".repeat(200)].map(text=>({text,clip:clipResourceV1(text)}));
writeFileSync(process.argv[2]!,JSON.stringify({version:1,cases,strings,argv,clips},null,1));
