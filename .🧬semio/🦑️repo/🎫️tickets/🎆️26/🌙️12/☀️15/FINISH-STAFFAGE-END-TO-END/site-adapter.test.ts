import { describe, it, expect } from "vitest";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const site = resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests");
for (const name of ["🧵️findings-worker", "📦️catalog-release", "🧵️flow-worker", "🧊️model-split", "🛟️stale-chunk", "🏷️label-fit", "🪟️idle-overview", "🧳️deferred-payload", "🚫️browser-externalized"]) {
  if (process.env.SITE_CASE && !name.includes(process.env.SITE_CASE)) continue;
  const adapter = (await import(pathToFileURL(resolve(site, name, "🟦️.ts")).href)).default;
  describe(name, () => {
    for (const [id, scenario] of Object.entries(adapter.scenarios) as [string, any][]) {
      it(id, async () => {
        const subject = await scenario.subject();
        const oracle = await scenario.oracle();
        expect(subject.projection).toEqual(oracle.projection);
      }, 120000);
    }
  });
}
