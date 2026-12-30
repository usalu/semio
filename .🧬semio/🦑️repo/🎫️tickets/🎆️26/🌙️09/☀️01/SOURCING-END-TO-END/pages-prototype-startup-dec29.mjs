import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { captureRelease, readReleaseInventory } from "./stage-pages.mjs";
import { nativeSiteIdentityForStartup } from "./pages-startup-probe.mjs";
import { smokePages } from "./pages-smoke.mjs";

const [directory, output, expectedSite] = process.argv.slice(2);
assert.ok(directory && output && expectedSite);
const owner = new AbortController();
const cancel = () => owner.abort(new Error("Prototype diagnostic cancelled"));
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const snapshot = await captureRelease(directory, { signal: owner.signal });
  const site = nativeSiteIdentityForStartup(await readReleaseInventory(directory), snapshot);
  assert.equal(site, expectedSite);
  console.log("Measuring existing Pages prototype", site);
  const startup = await smokePages(directory, undefined, {
    startupOnly: true,
    signal: owner.signal,
    progress: message => console.log(message),
  });
  assert.deepEqual(startup.map(profile => profile.locale), ["en-US", "de-DE"]);
  assert.deepEqual(await captureRelease(directory, { signal: owner.signal }), snapshot);
  owner.signal.throwIfAborted();
  await writeFile(output, JSON.stringify({ kind: "prototype-startup", site, inventory: snapshot, startup }, null, 2) + "\n", { flag: "wx" });
  for (const profile of startup) console.log(profile.locale, profile.firstRowMilliseconds, "ms to first Pool row");
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
