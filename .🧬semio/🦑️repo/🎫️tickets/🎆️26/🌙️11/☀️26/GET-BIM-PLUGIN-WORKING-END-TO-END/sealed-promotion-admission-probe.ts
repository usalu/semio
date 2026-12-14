import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const live = path.resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity");
const stage = path.join(import.meta.dir, "🗑️generated", "xr", "tree", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity");
const source = fs.readFileSync(path.join(stage, "🟦️.ts"), "utf8");
const fixture = JSON.parse(fs.readFileSync(path.join(stage, "🧪️tests", "🔣️.json"), "utf8"));
const temporary = fs.mkdtempSync(path.join(import.meta.dir, "🗑️generated", "xr-probe-"));
try {
  const resolved = source.replace(/from"(\.[^"]+)"/g, (_line, relative) => {
    const actual = path.resolve(live, relative);
    assert.equal(fs.statSync(actual).isFile(), true);
    return "from" + JSON.stringify(pathToFileURL(actual).href);
  });
  fs.writeFileSync(path.join(temporary, "probe.ts"), resolved);
  const { withSealedPromotionCapacityV1 } = await import(pathToFileURL(path.join(temporary, "probe.ts")).href);
  const results = [];
  for (const { mode, events: expected } of fixture) {
    const events: string[] = [];
    const controller = new AbortController();
    const parent = { id: "parent", cpu: 1, reservedMegabytes: mode === "small" ? 1 : 4096 };
    const flag = mode === "inherited" || mode === "small";
    const environment = { SEMIO_HOST_CAPACITY_GRANT: "parent", SEMIO_HOST_CAPACITY_PLAN: "ignored" };
    let resolveGrant;
    const grant = new Promise(resolve => { resolveGrant = resolve; });
    const run = withSealedPromotionCapacityV1(environment, () => {}, controller.signal, async (current, stop) => {
      assert.equal(stop, controller.signal);
      events.push("work:" + current.SEMIO_HOST_CAPACITY_GRANT);
      if (mode === "work-failed") throw Error("fixture operation failed");
    }, {
      read: () => flag ? parent : undefined,
      reserve: input => {
        events.push("reserve");
        assert.equal(input.environment.SEMIO_HOST_CAPACITY_GRANT, undefined);
        assert.equal(input.environment.SEMIO_HOST_CAPACITY_PLAN, undefined);
        assert.equal(input.signal, controller.signal);
        assert.equal(input.retainReservation, true);
        return { granted: grant, release: () => events.push("release"), ended: async () => { events.push("ended"); } };
      },
    });
    if (!flag) {
      assert.deepEqual(events, ["reserve"]);
      if (mode === "cancelled") controller.abort();
      resolveGrant(mode === "refused" ? undefined : { jobs: 1, megabytes: 768, environment: { SEMIO_HOST_CAPACITY_GRANT: "new" } });
    }
    if (["refused", "small", "work-failed", "cancelled"].includes(mode)) await assert.rejects(run);
    else await run;
    assert.deepEqual(events, expected);
    results.push({ mode, events });
  }
  console.log(JSON.stringify(results));
} finally {
  fs.rmSync(temporary, { recursive: true, force: true });
}
