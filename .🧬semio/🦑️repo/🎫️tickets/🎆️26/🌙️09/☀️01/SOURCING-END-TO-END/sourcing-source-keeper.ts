import { strict as assert } from "node:assert";
import { readFile, readdir, realpath, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { sourcingAcceptanceCutV1, withSourcingAcceptanceSourceV1 } from "./sourcing-acceptance-source.ts";
import { keeperJsonV1, keeperCandidateV1 } from "./sourcing-source-keeper-admission.ts";

const root = process.cwd(), generated = await realpath(join(import.meta.dir, "🗑️generated"));
const owner = await realpath(process.argv[2] ?? "");
assert.equal(dirname(owner), generated, "Owner must be a direct generated attempt");
const pid = Number((await readFile(join(owner, "owner.pid"), "utf8")).trim());
assert.ok(Number.isSafeInteger(pid) && pid > 1);
const { systemAncestryV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
const { serveInstanceLayoutV1, readServeInstanceLeaseV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts"));
const ancestry = (n: number) => systemAncestryV1(process.platform, n, 32);
const born = ancestry(pid).find((row: {pid:number}) => row.pid === pid)?.started;
assert.ok(born, "Owner must be alive at keeper admission");
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop); process.once("SIGTERM", stop);
const timeout = setTimeout(stop, 24 * 60 * 60 * 1000);
const pause = () => Bun.sleep(2000);
const outcome = () => keeperJsonV1(join(owner, "results.json"));
try {
  while (!controller.signal.aborted) {
    const result = await outcome();
    if (result && result.result !== 0) throw new Error("Browser lifecycle failed");
    const dirs = (await readdir(generated)).filter((name: string) => /^managed-[0-9]+$/u.test(name));
    const matches = [];
    for (const name of dirs) {
      const ready = await keeperJsonV1(join(generated, name, "ready.json"));
      if (keeperCandidateV1(ready, pid, born, ancestry)) matches.push({name, ready});
    }
    assert.ok(matches.length <= 1, "Multiple serving receipts belong to the owner");
    for (const {name, ready} of matches) {
      const cut = sourcingAcceptanceCutV1(ready.sourceCutDigest);
      assert.ok(cut, "A retained source cut is required");
      const layout = serveInstanceLayoutV1(root, ready.lease.owner, "sourcing", "prototype", cut);
      assert.deepEqual(readServeInstanceLeaseV1(layout), ready.lease, "Serving lease changed");
      await withSourcingAcceptanceSourceV1(root, cut, async ({sourceRoot, ingressSha256}) => {
        assert.equal(ingressSha256, ready.ingressSha256, "Readiness source differs");
        assert.deepEqual(readServeInstanceLeaseV1(layout), ready.lease, "Serving lease changed during admission");
        await writeFile(join(owner, "source-keeper.json"), JSON.stringify({version:1, ownerPid:pid, ownerStarted:born, managed:name, sourceCutDigest:cut.sourceDigest, sourceRoot, ingressSha256}) + "\n", {flag:"wx", mode:0o600});
        console.log(`[source-keeper] holding ${cut.sourceDigest}`);
        while (!controller.signal.aborted) {
          const state = await outcome();
          if (state && state.result !== 0) throw new Error("Browser lifecycle failed");
          await pause();
        }
      }, controller.signal);
      process.exitCode = 0;
      break;
    }
    if (controller.signal.aborted) break;
    if (!ancestry(pid).some((row: {pid:number;started:string}) => row.pid === pid && row.started === born)) throw new Error("Owner exited before source custody");
    await pause();
  }
} finally { clearTimeout(timeout); process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
