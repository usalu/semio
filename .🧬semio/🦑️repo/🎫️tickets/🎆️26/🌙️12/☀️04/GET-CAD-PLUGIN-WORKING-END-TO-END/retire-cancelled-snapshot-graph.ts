import { readFileSync } from "node:fs";
import { requestHostStatusV1, retireHostServiceV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs";
const live = "/Users/ueli/Documents/semio";
const root = "/Users/ueli/.l/3f08/s/repo";
const state = live + "/.cache";
const [id, implementation, pidText, birthText] = process.argv.slice(2);
const only = Number(pidText), birth = Number(birthText);
if (!/^\d{8}T\d{9}Z-[a-z0-9-]+$/u.test(id ?? "") || !/^[a-f0-9]{64}$/u.test(implementation ?? "") || !Number.isSafeInteger(only) || only <= 1 || !Number.isSafeInteger(birth)) throw Error("Exact cancelled run and graph identity required");
const run = JSON.parse(readFileSync(state + "/f/runs/" + id + "/run.json", "utf8"));
if (run.id !== id || run.command !== "repo run @semio-tech/cad-cad-rs:build" || run.state !== "cancelled" || run.signal !== 2 || run.exitCode !== 130) throw Error("Exact cancelled CAD run required");
const environment = { ...process.env, SEMIO_MACHINE_STATE_DIRECTORY: state, SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT: live };
let inspected = false;
const status = async (input: Parameters<typeof requestHostStatusV1>[0]) => {
  const found = await requestHostStatusV1(input);
  if (!inspected) {
    if (!found || found.pid !== only || found.identity?.root !== root || found.identity?.state !== state || found.clients !== 1 || found.queue !== 0 || found.inFlight !== 0 || found.sliceWorkers?.length !== 0 || found.reload?.sinceMs !== birth || found.reload.sinceMs < run.startedAtMs || found.reload.sinceMs > run.finishedAtMs) throw Error("Exact idle graph service of the cancelled source run required");
    inspected = true;
  }
  return found;
};
const result = await retireHostServiceV1({ root, implementation, only, environment, status });
console.log(JSON.stringify(result));
if (!inspected || !result.retired || result.pid !== only) process.exitCode = 1;
