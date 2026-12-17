import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/[/\\]$/u, "");
const module = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs", import.meta.url);
const { requestHostStatusV1, retireHostServiceV1 } = await import(module.href);
const [implementation, pidText, replacement, replacementPidText] = process.argv.slice(2);
const only = Number(pidText);
const digest = /^[a-f0-9]{64}$/u;
if (!digest.test(implementation ?? "") || !Number.isSafeInteger(only) || only <= 1) throw Error("Exact graph implementation and process required");
let successorVerified = false;
if (replacement !== undefined) {
  const replacementPid = Number(replacementPidText);
  if (!digest.test(replacement) || replacement === implementation || !Number.isSafeInteger(replacementPid) || replacementPid <= 1 || replacementPid === only) throw Error("Distinct replacement graph implementation and process required");
  const next = await requestHostStatusV1({root, implementation: replacement});
  successorVerified = next?.pid === replacementPid && next.identity?.root === root;
  if (!successorVerified) throw Error("Replacement graph service did not answer at its exact endpoint");
}
const request = { implementation, root, only };
let verified = false;
const status = async (input: Parameters<typeof requestHostStatusV1>[0]) => {
  const found = await requestHostStatusV1(input);
  const hasReload = ["pending", "failed"].includes(found?.reload?.state) && digest.test(found?.reload?.next ?? "") && found.reload.next !== implementation;
  if (!verified && found && (found.pid !== only || found.identity?.root !== root || found.clients > 1 || found.queue !== 0 || found.inFlight !== 0 || found.sliceWorkers?.length || !successorVerified && !hasReload)) {
    throw Error(`The exact superseded graph service is no longer idle (${JSON.stringify({ pid: found.pid, root: found.identity?.root, clients: found.clients, queue: found.queue, inFlight: found.inFlight, workers: found.sliceWorkers?.length, reload: found.reload?.state, next: found.reload?.next })})`);
  }
  verified = true;
  return found;
};
console.log(JSON.stringify(await retireHostServiceV1({ ...request, status })));
