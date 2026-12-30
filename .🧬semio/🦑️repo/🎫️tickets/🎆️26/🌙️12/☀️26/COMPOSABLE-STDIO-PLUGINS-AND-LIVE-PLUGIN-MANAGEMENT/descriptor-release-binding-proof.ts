import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };
import cases from "./descriptor-release-binding.cases.json" with { type: "json" };
import { awaitDescriptorReleaseReceiptV1 } from "./descriptor-launch-observation";

const owners = roster.owners.map(owner => owner.id);
const prefix = "repo run workspace:components --output=stream";
const args = " -- describe " + owners.join(" ") + " --profile prototype --snapshot-sources";
const exact = prefix + args;
const db = new Database(":memory:");
try {
  const oracle = db.query(`select (case
    when ?3 then 'waiting'
    when ?1 in ('exact','with-configuration') and (select value from json_each(?2) where value in ('exact','exact-failed','exact-running') order by key desc limit 1) = 'exact' then 'completed'
    else 'stopped' end) state`);
  for (const row of cases) {
    let command = exact;
    if (row.declaration === "with-configuration") command = prefix + " --configuration=prototype" + args;
    if (row.declaration === "missing-owner") command = exact.replace(" stdio-video", "");
    if (row.declaration === "no-snapshot") command = exact.replace(" --snapshot-sources", "");
    const ids = row.records.map((_, index) => "20261227T043113749Z-" + (100 + index) + "-34mt7e");
    const contents = ["[components] running " + command + " (Ctrl+C)", ...ids.map(id => "Run " + id + ": output and log")].join("\n");
    const observation = await awaitDescriptorReleaseReceiptV1(contents, row.alive, id => {
      const state = row.records[ids.indexOf(id)];
      if (state === "missing") return Promise.resolve(null);
      const failed = state === "exact-failed", running = state === "exact-running";
      return Promise.resolve({ id, command: state?.startsWith("exact") ? command.slice(0, 200) : "repo tools exec --light bun -- worker.ts", state: running ? "running" : failed ? "failed" : "finished", exitCode: running ? undefined : failed ? 75 : 0 });
    });
    assert.equal(observation.state, row.expected, row.name);
    assert.equal(observation.state, (oracle.get(row.declaration, JSON.stringify(row.records), +row.alive) as { state: string }).state);
    if (observation.state === "completed") assert.equal(observation.run, ids[row.offset!], row.name);
  }
} finally {
  db.close();
}
console.log("Descriptor release binding matched " + cases.length + " cases against SQLite");
