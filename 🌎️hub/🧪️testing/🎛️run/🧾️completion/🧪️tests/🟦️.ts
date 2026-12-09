import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {CAD_ROOT_COMPLETION_MARKER_V1,completeOwnedCadRootV1,requireCadRootCompletionV1} from "../🟦️.ts";
test("CAD root completion requires exactly one complete terminal marker",()=>{const validate=new Ajv({strict:true}).compile(schema.definitions.Cases);expect(validate(fixture)).toBe(true);for(const row of fixture.cases){let accepted=true;try{requireCadRootCompletionV1(row.output);}catch{accepted=false;}expect(accepted).toBe(row.accepted);}});

import {readFileSync} from "node:fs";
import {join} from "node:path";
test("owned CAD completion is emitted once only after the actual operation succeeds",async()=>{const output:string[]=[];let completed=false;await completeOwnedCadRootV1(async()=>{completed=true;},line=>{expect(completed).toBe(true);output.push(line);});expect(output).toEqual([CAD_ROOT_COMPLETION_MARKER_V1+"\n"]);await expect(completeOwnedCadRootV1(async()=>{throw Error("failed");},line=>output.push(line))).rejects.toThrow("failed");expect(output).toHaveLength(1);});
test("both adapters share the genuine owned scenario",()=>{const root=process.cwd(),testSource=readFileSync(join(root,"🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts"),"utf8"),runner=readFileSync(join(root,"🌎️hub/🧪️testing/🎛️run/🟦️.ts"),"utf8"),scenario=readFileSync(join(root,"🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts"),"utf8");expect(testSource.indexOf("console.log(CAD_ROOT_COMPLETION_MARKER_V1)")).toBeGreaterThan(testSource.indexOf("await receiveScriptProcessInvocation("));expect(testSource).toContain("runAuthenticatedCadRootV1(");expect(runner).toContain("runAuthenticatedCadRootV1(invocation,actual,\"sqlite\",sourceScope)");expect(scenario).toContain("withBuiltLocalHubHostV1(");expect(scenario).toContain("withPublishedIsolatedTrustedCatalogV1");expect(runner.match(/process\.env\.HUB_CAD_ROOT_E2E/g)).toHaveLength(1);expect(runner).toContain("budgetMs:cadBudget.testMs");});
test("the shared scenario refuses fabricated invocation and control before any build",async()=>{const {runAuthenticatedCadRootV1}=await import("../../../../🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts");await expect(runAuthenticatedCadRootV1({} as never,{} as never,"sqlite")).rejects.toThrow();});
