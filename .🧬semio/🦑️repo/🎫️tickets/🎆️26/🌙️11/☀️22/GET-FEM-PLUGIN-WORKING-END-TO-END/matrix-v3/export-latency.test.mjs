import { expect, it } from "vitest";
import { coreChecks } from "./checks-core.mjs";
import { APPS } from "./apps.mjs";

const sleep = ms => new Promise(r => setTimeout(r, ms));
const exportCheck = key => coreChecks({ ...APPS[key], key }).find(c => c.id === "io.export");

for (const key of ["2d", "3d"]) it(`${key} export latency counts from the execute click, not from verb discovery`, async () => {
  const lats = [];
  const x = {
    dirs: { out: process.env.TEMP ?? "." }, execAt: 0,
    page: { waitForEvent: () => new Promise(res => { x.fire = () => { res({ saveAs: async () => { throw new Error("stop"); }, suggestedFilename: () => "a.semio-archive" }); }; }) },
    lat: ms => lats.push(ms),
    runAction: async () => { await sleep(600); x.execAt = Date.now(); await sleep(50); x.fire(); },
  };
  await exportCheck(key).run(x).catch(() => {});
  expect(lats).toHaveLength(1);
  expect(lats[0]).toBeLessThan(400);
  expect(lats[0]).toBeGreaterThanOrEqual(40);
});
