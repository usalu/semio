/** 📏 Tests the actual retained capacity-run preparer with the shared policy and schema. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [root, ajvPath, mode] = process.argv.slice(2);
const framework = join(root!, "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const owned = join(framework, "📏️decision/🧭️run");
const product = join(root!, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity");
const read = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const [{ default: Ajv }, boundary, host, cases, {prepareCapacityRunV1}, {planHostCapacityV1}, {BUILD_HOST_CAPACITY_POLICY_V1}] = await Promise.all([
  import(pathToFileURL(ajvPath!).href), read(join(owned,"🧬️schema/🔣️.json")), read(join(framework,"🧬️schema/🔣️.json")), read(join(owned,"🧪️tests/🔣️.json")),
  import(pathToFileURL(join(product,"⌨️command/🟦️.ts")).href), import(pathToFileURL(join(framework,"📏️decision/🟦️.ts")).href),
  import(pathToFileURL(join(product,"🎛️control/🟦️.ts")).href),
]);
const validator = new Ajv({allowUnionTypes:true}).addSchema(host).addSchema(boundary);
const validateCase = validator.compile({$ref:boundary.$id+"#/definitions/Case"});
const validateRequest = validator.compile({$ref:host.$id+"#/definitions/Request"});
const validatePlan = validator.compile({$ref:host.$id+"#/definitions/Plan"});
const results: Record<string,unknown> = {};
for (const row of cases) {
  assert(validateCase(row), JSON.stringify(validateCase.errors));
  const split = row.args.indexOf(boundary.definitions.Protocol.const.boundary);
  const head = row.args.slice(0, split < 0 ? undefined : split);
  const tail = split < 0 ? [] : row.args.slice(split+1);
  let categorized;
  try {
    const environment = row.priority === undefined ? {} : {[host.definitions.Protocol.const.priorityEnvironment]:row.priority};
    const prepared = await prepareCapacityRunV1(head,tail,{environment},BUILD_HOST_CAPACITY_POLICY_V1,()=>"fixture-1234");
    if (row.expect==="deferred") continue;
    assert.equal(row.expect,"request",row.name);
    const plan = planHostCapacityV1(BUILD_HOST_CAPACITY_POLICY_V1,{totalMegabytes:row.total},prepared.request,row.grantedJobs);
    assert(validateRequest(prepared.request), JSON.stringify(validateRequest.errors));
    assert(validatePlan(plan), JSON.stringify(validatePlan.errors));
    const authority = prepared.operation === boundary.definitions.Protocol.const.interactiveService ? "fresh" : "ordinary";
    assert.equal(authority,row.authority,row.name);
    results[row.name] = {request:prepared.request, plan, argv:tail, authority};
    continue;
  } catch (error) {
    if (row.expect==="deferred") continue;
    const message = (error as Error).message;
    if (message.includes("Capacity run requires a command")) categorized="no-command";
    else if (message.includes("Interactive service requires --memory")) categorized="interactive-memory";
    else if (message.includes("Capacity option --unit requires")) categorized="invalid-unit";
    else if (message.includes("Unknown capacity operation:")) categorized="unknown-operation";
    else if (/Capacity option --(memory|cpu|jobs) requires/u.test(message)) categorized=message.match(/--(memory|cpu|jobs)/u)?.[1];
    else if (/closed|geschlossen|request|Anfrage/iu.test(message) && row.expect==="request-bounds") categorized="request-bounds";
    else throw error;
  }
  assert.equal(categorized,row.expect,row.name);
}
if (mode==="measure") console.log(JSON.stringify(results,null,2));
else {
  assert.deepEqual(results,await read(join(owned,"🧪️tests/prepared.json")));
  console.log(JSON.stringify({cases:cases.length, prepared:Object.keys(results).length, ajv:true}));
}
