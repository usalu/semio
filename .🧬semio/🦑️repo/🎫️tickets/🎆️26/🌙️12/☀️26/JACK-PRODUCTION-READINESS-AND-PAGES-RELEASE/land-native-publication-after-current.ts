import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { coreSteadyReleaseLineV1, openingRetirementReleaseLineV1, requireSingleLandedBatchV1, releaseContinuationCutLine, releaseRunId, requireReleaseRunCut, requirePreparationBatchLog, releasePreparationStages, requireManagedSourceCut } from "./release-run-cut";
import { releaseComponentPins } from "./verify-component-snapshot";
import { runRecordedRepoV1 } from "./repo-recorded-child";
import { verifyCompactLandToolV1 } from "./wait-for-compact-land-tool";
import { openingRetirementEntriesV1 } from "./opening-retirement-rows";
import openingStage from "./opening-retirement-pins.json";

const root = process.cwd();
const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const scoped = relative(root, ticket);
const pathOf = (name: string) => join(scoped, name);
const [landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun,option,...extra] = process.argv.slice(2);
assert(landingRun && cancellationRun && editorRun && lockRun && preparationRun && managedRun && (!option || option === "--check") && extra.length===0);
const cut={landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun};
const prepare=["tools","exec","--light","bun","--",pathOf("prepare-jack-publication-successor.ts"),managedRun,preparationRun];
for(const id of Object.values(cut))assert.match(id,releaseRunId);
assert.equal(new Set(Object.values(cut)).size,6);
const currentCommand=["repo tools exec --light bun --",pathOf("land-current-jack-release.ts"),cancellationRun,editorRun,lockRun,preparationRun,managedRun].join(" ");
const predecessors = new Map([
  [landingRun,currentCommand],
  [managedRun,["repo tools exec --light bun --",pathOf("nq-gate.ts"),preparationRun].join(" ")],
  [preparationRun, ["repo land batch --json",...releasePreparationStages.map(stage => pathOf("🗑️generated/"+stage))].join(" ")],
]);
assert.equal(predecessors.size,3);
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

async function states() {
  return Promise.all([...predecessors].map(async ([id, command]) => {
    const record = JSON.parse(await readFile(join(root,".cache","f","runs",id,"run.json"),"utf8"));
    assert.equal(record.id,id);
    assert.equal(record.command, new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true}));
    if (record.state === "running") process.kill(record.pid,0);
    else {
      assert.equal(record.state,"finished",id);
      assert.equal(record.exitCode,0,id);
      if(id===landingRun)requireReleaseRunCut(await readFile(join(root,".cache","f","runs",id,"output.log"),"utf8"),{cancellationRun,editorRun,lockRun,preparationRun,managedRun});
      if(id===managedRun)requireManagedSourceCut(await readFile(join(root,".cache","f","runs",id,"output.log"),"utf8"),preparationRun);
      if(id===preparationRun)requirePreparationBatchLog(await readFile(join(root,".cache","f","runs",id,"output.log"),"utf8"));
    }
    return [id, record.state] as const;
  }));
}

async function run(args:string[], ownRecord = false) {
  stop.signal.throwIfAborted();
  const env = {...process.env};
  if (ownRecord) {
    delete env.SEMIO_RUN_ID;
    delete env.SEMIO_RUN_DIRECTORY;
  }
  const child = Bun.spawn(["repo",...args],{cwd:root, env, stdin:"ignore", stdout:"inherit", stderr:"inherit", signal:stop.signal});
  assert.equal(await child.exited,0,args[0]+" did not pass");
}

try {
  if (option === "--check") {
    console.log(JSON.stringify(Object.fromEntries(await states())));
  } else {
    console.log("Waiting for the managed release, guide, accessibility, core transport and exporter landings.");
    while ((await states()).some(([,state]) => state === "running")) await delay(20_000, undefined, {signal:stop.signal});
    const lock = preparePersistentPhysicalLockV1(join(generated,"jack-browser-descriptor-dispatch.l"));
    try {
      assert(lock.tryLock("exclusive"), "The Jack descriptor already has an owner");
      await verifyCompactLandToolV1(root);
      assert.equal(openingStage.stage,"q9","The release requires the exact Original source handoff");
      await openingRetirementEntriesV1(generated);
      lock.verify();
      await run([...prepare,"--write"]);
      const o1 = await runRecordedRepoV1(root,["land","batch","--json",pathOf("🗑️generated/o1")],stop.signal);
      requireSingleLandedBatchV1(o1.log,"o1");
      await run([...prepare,"--verify-live"]);
      const core = await runRecordedRepoV1(root,["tools","exec","--light","bun","--",pathOf("land-core-steady.ts"),o1.record.id],stop.signal);
      console.log(coreSteadyReleaseLineV1({o1Run:o1.record.id,producerRun:core.record.id}));
      const openingPath = pathOf("land-opening-retirement.ts");
      const verifyOpeningSource = async () => assert.equal(createHash("sha256").update(await readFile(join(root,openingPath))).digest("hex"),"af41922e5a1e85304f8094e46057f5b5b0f91ef7812ee2c8f822864d0159d23b");
      await verifyOpeningSource();
      const opening = await runRecordedRepoV1(root,["tools","exec","--light","bun","--",openingPath,core.record.id,o1.record.id],stop.signal);
      await verifyOpeningSource();
      console.log(openingRetirementReleaseLineV1({o1Run:o1.record.id,coreRun:core.record.id,producerRun:opening.record.id}));
      lock.verify();
      for (const {path,sha256} of releaseComponentPins) {
        const bytes = await readFile(join(root,path));
        assert.equal(createHash("sha256").update(bytes).digest("hex"),sha256,path);
      }
      await run(["dev","browser-describe","trinity"], true);
      console.log(releaseContinuationCutLine(cut));
    } finally { lock.close(); }
  }
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
