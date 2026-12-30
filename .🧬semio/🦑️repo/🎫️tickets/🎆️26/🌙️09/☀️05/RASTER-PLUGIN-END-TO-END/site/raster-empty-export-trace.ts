import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import type { Page } from "playwright";

const file = "chunk-dlS73MT_.js";
const hash = "45b63094b46b4cb7bc9e775de6ee778424c73be922c0c1d84fec5d2eedb152e9";
const affected = '/^exportPng$/i.test(g.commandAddress?.commandId??g.action)';
const hooks = [
  ['try{he=await Vgr(p,h.instanceId,g,', `try{${affected}&&console.info("[RASTER-EMPTY-EXPORT] invoke",h.instanceId);he=await Vgr(p,h.instanceId,g,`],
  ['const be=v4(he.output);if(V?.admit', `const be=v4(he.output);${affected}&&console.info("[RASTER-EMPTY-EXPORT] reply",String(be?.operation),String(be?.generationValue));if(V?.admit`],
  ['const Ce=await l(p,h.instanceId,be?.operation);oe?.settle', `const Ce=await l(p,h.instanceId,be?.operation);${affected}&&console.info("[RASTER-EMPTY-EXPORT] terminal",Ce===null?"absent":Ce.fault?.fault.code??"applied");oe?.settle`],
] as const;

/** 🔎️ Observes dispatch and operation receipts on one previously verified active build. */
export async function installRasterEmptyExportTraceV1(page: Page): Promise<void> {
  await page.route(`**/assets/${file}`, async (route) => {
    const response = await route.fetch();
    const bytes = await response.body();
    assert.equal(createHash("sha256").update(bytes).digest("hex"), hash);
    let code = bytes.toString("utf8");
    for (const [needle, insertion] of hooks) {
      const at = code.indexOf(needle);
      assert.ok(at >= 0 && code.indexOf(needle, at + needle.length) < 0, "Empty export trace anchor must match once");
      code = code.slice(0, at) + insertion + code.slice(at + needle.length);
    }
    const headers = { ...response.headers() };
    delete headers["content-length"];
    delete headers.etag;
    await route.fulfill({ response, headers, body: code });
  });
}
