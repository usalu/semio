import assert from "node:assert/strict";
import {trustedBootstrapSelectionFindingsV1} from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import fixture from "../../../../../../../🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🧫️fixtures/🛫️catalog-selection-preflight/🔣️.json" with {type:"json"};
for(const c of fixture.cases){const findings=trustedBootstrapSelectionFindingsV1(c.profileId,c.packages as never);assert.equal(findings.length,c.findings.length,c.id+": "+findings.join(","));c.findings.forEach((s,i)=>assert(findings[i]?.startsWith(s),c.id))}console.log("PASS canonical "+fixture.cases.length+" selection cases");
