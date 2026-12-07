import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const [moduleDirectory, nativeCompanion] = process.argv.slice(2).map((path) => resolve(path));
const ticket = dirname(fileURLToPath(import.meta.url));
const root = join(ticket, "🗑️generated", "sched-merge");
mkdirSync(root, {recursive:true});
const directory = mkdtempSync(join(root, "store-"));
const vector = JSON.parse(readFileSync(join(moduleDirectory, "🎟️ticket", "🧪️tests", "merge.json"), "utf8"));
const { decideSubmitV1, SCHEDULER_POLICY_V1: policy } = await import(pathToFileURL(join(moduleDirectory, "🟦️.ts")).href);
const { createFileSchedulerStoreV1 } = await import(pathToFileURL(join(moduleDirectory, "💾️store", "🟦️.ts")).href);
const store = createFileSchedulerStoreV1(directory, policy, {host: () => ({budgetMegabytes:0})});
for (const row of vector.requests.slice(0, 2)) {
  const request = {...vector.base, id:row.id, key:row.key, merge:{group:row.group, part:row.part},
    estimate:{class:"test", floorMegabytes:row.reserve, limitMegabytes:row.reserve}};
  const outcome = await store.transact((state, at) => {
    const {events, outcome} = decideSubmitV1(policy, state, request, at);
    return {events, result:outcome};
  }, undefined, "submit");
  assert.deepEqual(outcome, {kind:row.admission, jobId:row.job});
}
await store.transact((_, at) => ({events:[{type:"started", at, jobId:"owner", runner:"owner", reserveMegabytes:vector.reserve}], result:undefined}), undefined, "start");
const child = Bun.spawn([nativeCompanion, "rust_watches_a_group_completed_by_the_typescript_writer", "--nocapture"], {
  env:{...process.env, SEMIO_TEST_SCHEDULER_MERGE_DIRECTORY:directory}, stdout:"pipe", stderr:"pipe"
});
const streams = Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text()]);
try {
  const deadline = performance.now() + 5000;
  while ((await store.snapshot()).running[0]?.tickets !== 3) {
    assert.ok(performance.now() < deadline, "Native watcher did not publish its ticket");
    await Bun.sleep(20);
  }
  await store.transact((_, at) => ({events:[{type:"completed", at, jobId:"owner", exit:"ok", parts:vector.completion}], result:undefined}), undefined, "complete");
  assert.equal(await child.exited, 0, (await streams).join("\n"));
  const events = readFileSync(join(directory, "log.ndjson"), "utf8").trimEnd().split("\n").map((line) => JSON.parse(line).e);
  const late = events.find((event) => event.type === "attached" && event.subscriber.ticket === "late");
  assert.equal(late?.jobId, "owner");
  assert.equal(late?.subscriber.part, vector.parts.owner);
  assert.deepEqual((await store.snapshot()).finished[0].partExits, vector.verdicts);
  console.log(JSON.stringify({directory, late, verdicts:vector.verdicts}));
} finally {
  if (child.exitCode === null) child.kill();
  await child.exited;
}
