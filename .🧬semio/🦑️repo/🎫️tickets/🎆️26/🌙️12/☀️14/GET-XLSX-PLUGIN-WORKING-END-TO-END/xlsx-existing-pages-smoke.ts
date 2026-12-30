import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync } from "node:fs";
import { join } from "node:path";
import { profileFixture } from "./profile-smoke-fixture.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { session } from "./xlsx-window-model-harness.ts";

const [directory, receipt] = process.argv.slice(2);
assert(directory && /^[a-f0-9]{64}$/u.test(receipt ?? ""));
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, {recursive:true});
const output = mkdtempSync(join(generated, "pages-baseline-"));
const server = Bun.spawn(["repo","tools","exec","--light","bun","--",
  join(import.meta.dir, "site-publisher-1224", "serve.ts"), directory, "0",
  join(output, "requests.log"), receipt], {stdout:"pipe",stderr:"inherit"});
try {
  const stream = server.stdout.getReader();
  const decoder = new TextDecoder();
  const deadline = AbortSignal.timeout(45_000);
  let pending = "", url: string|undefined;
  const timedOut = new Promise<never>((_, reject)=>deadline.addEventListener("abort",()=>reject(deadline.reason),{once:true}));
  while (!url) {
    const {value,done} = await Promise.race([stream.read(),timedOut]);
    assert(!done, "managed Pages server exited before announcing a URL");
    pending += decoder.decode(value,{stream:true});
    url = pending.match(/^http:\/\/127\.0\.0\.1:[0-9]+\/$/m)?.[0];
    assert(pending.length <= 16_384, "unexpected managed Pages server output");
  }
  stream.releaseLock();
  await verifyServedReceipt(url, receipt);
  console.log("The existing Pages receipt matched", receipt);
  const test = await session("en", url, output);
  try {
    await test.boot();
    assert(test.verdicts.every(visit=>visit.status!=="fail"), JSON.stringify(test.verdicts));
    console.log("PASS browser shell, startup and locale");
    const opened = await test.openViaPicker(profileFixture(false), "Baseline.xlsx", 2, "s.stdio.xlsx@ecma-376/transitional#editor");
    assert(opened.opened.length>=2, JSON.stringify(opened.notes));
    const data = test.page.getByRole("treeitem").filter({hasText:"Data"}).first();
    assert(await test.waitFor(30_000,()=>data.isVisible()), "imported Data sheet did not appear");
    console.log("PASS Transitional workbook import and workbook tree");
  } finally { await test.browser.close(); }
} finally {
  server.kill();
  await server.exited;
}
