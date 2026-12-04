import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {requireCadRootCompletionV1} from "../🟦️.ts";
test("CAD root completion requires exactly one complete terminal marker",()=>{const validate=new Ajv({strict:true}).compile(schema.definitions.Cases);expect(validate(fixture)).toBe(true);for(const row of fixture.cases){let accepted=true;try{requireCadRootCompletionV1(row.output);}catch{accepted=false;}expect(accepted).toBe(row.accepted);}});

import {readFileSync} from "node:fs";
import {join} from "node:path";
test("owned CAD test publishes and checks the completion after real execution",()=>{const root=process.cwd(),testSource=readFileSync(join(root,"🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts"),"utf8"),runner=readFileSync(join(root,"🌎️hub/🧪️testing/🎛️run/🟦️.ts"),"utf8");expect(testSource.indexOf("console.log(CAD_ROOT_COMPLETION_MARKER_V1)")).toBeGreaterThan(testSource.indexOf("await receiveScriptProcessInvocation("));expect(runner).toContain("cadBudget.cadRoot)requireCadRootCompletionV1(output)");expect(runner.match(/process\.env\.HUB_CAD_ROOT_E2E/g)).toHaveLength(1);expect(runner).toContain("budgetMs:cadBudget.testMs");});
