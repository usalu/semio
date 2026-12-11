import { gzipSync } from "node:zlib";
import { assert, chromium } from "./journey-kit.ts";
import { archiveGateHeaders, archiveGateRequest, instrumentArchiveGate } from "./journey-archive-gate.ts";

const source = 'class ArchiveTransfer { async drive(answer, signal, host, step, completed, progress) { documentArchiveLoadReplyV1(); progress?.(answer.status); if (step.outcome.kind === "ready") return { completed }; } } globalThis.__archiveScriptExecuted = true;';
const body = gzipSync(source);
const driver = "/test/🧳️archive-transfer/🟦️.ts";
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (decodeURI(new URL(request.url).pathname) === driver) {
      return new Response(body, {
        headers: { "content-encoding": "gzip", "content-length": String(body.length), "content-type": "text/javascript", etag: '"original"' },
      });
    }
    return new Response(`<script type="module" src="${encodeURI(driver)}?v=probe"></script>`, { headers: { "content-type": "text/html; charset=utf-8" } });
  },
});
const browser = await chromium.launch({ headless: true }).catch(error => { server.stop(true); throw error; });
try {
  const page = await browser.newPage();
  const patched = instrumentArchiveGate(source)!;
  await page.route(archiveGateRequest, async route => {
    const response = await route.fetch();
    assert.equal(await response.text(), source);
    await route.fulfill({ response, body: patched.source, headers: archiveGateHeaders(response.headers()) });
  });
  const reply = page.waitForResponse(response => archiveGateRequest(new URL(response.url())), { timeout: 5000 });
  await page.goto(server.url.href);
  const headers = await (await reply).allHeaders();
  assert.equal(headers["content-length"], String(Buffer.byteLength(patched.source)));
  assert.equal(headers["content-encoding"], undefined);
  assert.equal(headers.etag, undefined);
  await page.waitForFunction(() => Reflect.get(globalThis, "__archiveScriptExecuted") === true, undefined, { timeout: 5000 });
  console.log("Chromium executed the instrumented module with updated representation headers");
} finally {
  await browser.close();
  server.stop(true);
}
