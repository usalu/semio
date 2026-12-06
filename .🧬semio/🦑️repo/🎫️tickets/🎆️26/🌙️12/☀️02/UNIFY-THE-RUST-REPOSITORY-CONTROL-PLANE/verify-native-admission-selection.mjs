import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [root, ajv] = process.argv.slice(2);
const framework = resolve(root, "🧰️framework");
const base = resolve(framework, "🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const selection = resolve(base, "🎫️gate/🚪️selection");
const load = (file) => JSON.parse(readFileSync(file, "utf8"));
const mod = (path) => import(pathToFileURL(path).href);
const { default: Ajv } = await mod(ajv);
const { hostWardenHoldsV1 } = await mod(resolve(base, "🛡️warden/🟦️.ts"));
const { decideHostCapacityV1, evaluateHostCapacityV1, withUnmanagedHostV1 } = await mod(resolve(base, "📏️decision/🟦️.ts"));
const { decideLaneAdmissionV1, hostLaneRowV1 } = await mod(resolve(base, "🛤️lanes/🚪️admission/🟦️.ts"));
const wardenPolicy = load(resolve(base, "🛡️warden/🧬️schema/🔣️.json")).definitions.Policy.const;
const build = load(resolve(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"));
const schema = load(resolve(selection, "🧬️schema/🔣️.json"));
const validator = new Ajv({ strict: true });
function cases(file, kind) {
  const values = load(resolve(selection, "🧪️tests", file));
  const validate = validator.compile({ definitions: schema.definitions, $ref: "#/definitions/" + kind });
  for (const value of values) assert.equal(validate(value), true, JSON.stringify(validate.errors));
  return values;
}

const wardenCases = cases("🔣️.json", "WardenCase");
for (const row of wardenCases) {
  assert.equal(hostWardenHoldsV1(wardenPolicy, row.warden, row.need, row.now, row.operation), row.hold, row.name);
}
const decisionCases = cases("decisions.json", "DecisionCase");
for (const row of decisionCases) {
  const policy = structuredClone(build.hostCapacity);
  if (row.adjustReserve) {
    policy.memory.interactiveReserveBasisPoints = 0;
    policy.memory.interactiveReserveMinimumMegabytes = 0;
  }
  const host = { version: 1, atMs: row.now, platform: "darwin", cores: 10, totalMegabytes: row.total,
    availableMegabytes: row.available, pressure: "normal", swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0,
    load: 1, openFiles: 100, openFilesMaximum: 250000, attachedImages: 0 };
  const id = "pending-1234";
  const request = { id, operation: row.operation, priority: row.priority, preferredJobs: 1, minimumJobs: 1,
    fixedMegabytes: 0, perJobMegabytes: row.wanted, minimumMegabytes: row.wanted, cpuPerJob: 1, retainReservation: true };
  const waiter = { request, arrivedAtMs: row.now, pid: 432, startMs: row.now - 50 };
  const grants = [{ revision: 1, id: "running-1234", operation: row.heldOperation, jobs: 1, cpu: 1,
    reservedMegabytes: row.held, retainReservation: true, priority: "batch", observedMegabytes: 0,
    admittedAtMs: row.now - row.heldAge, pid: 321, startMs: 1000, bootAtMs: 100000 }];
  const adjusted = withUnmanagedHostV1(host, grants);
  const evaluation = evaluateHostCapacityV1(policy, adjusted, grants, [waiter], row.now);
  const answer = evaluation.decisions.find((entry) => entry.id === id);
  const unloaned = decideHostCapacityV1(policy, adjusted, grants, [waiter], row.now).decisions.find((entry) => entry.id === id);
  assert.ok(answer && unloaned, row.name);
  let result = answer.reason;
  if (answer.verdict === "admit") {
    const lane = decideLaneAdmissionV1({ ...request, rows: grants.map((grant) => hostLaneRowV1(grant, policy, row.now)),
      waiters: [waiter], requestId: id, nowMs: row.now, needMegabytes: row.wanted, wantedMegabytes: answer.reservedMegabytes,
      budgetMegabytes: Math.floor((row.total - evaluation.floorMegabytes) * policy.memory.budgetBasisPoints / 10000), waitedMilliseconds: 0 });
    result = unloaned.verdict === "wait" ? "loan" : lane.decision.verdict === "wait" ? "lane" : "admit";
  }
  assert.equal(result, row.result, row.name);
}
console.log("Ajv schema and retained TypeScript match " + wardenCases.length + " warden and " + decisionCases.length + " grant vectors.");
