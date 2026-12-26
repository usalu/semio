/** 🔁️ Checks that a same-origin CAD upgrade can read and edit the prior browser document. */
import assert from "node:assert/strict";
import { createServer, request } from "node:http";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session, shape, sleep } from "./production/checks-lib.mjs";

const previous = await serveStaticSite(process.argv[2]);
const next = await serveStaticSite(process.argv[3]);
const requireRetained = process.argv.includes("--require-retained");
const previousEntry = await readFile(join(process.argv[2], "index.html"), "utf8");
const previousPrefix = /\/r\/[a-f0-9]{12}\//u.exec(previousEntry)?.[0];
let current = previous;
const transfers = { previous: { requests: 0, bytes: 0 }, upgraded: { requests: 0, bytes: 0 } };
const proxy = createServer((incoming, outgoing) => {
  const { pathname, search } = new URL(incoming.url, "http://127.0.0.1");
  const origin = !requireRetained && previousPrefix && pathname.startsWith(previousPrefix) ? previous.origin : current.origin;
  const upstream = request(new URL(pathname + search, origin), { method: incoming.method }, response => {
    if (response.statusCode === 200 && pathname.includes("/semio-parts/")) {
      const transfer = current === previous ? transfers.previous : transfers.upgraded;
      transfer.requests++;
      response.on("data", chunk => { transfer.bytes += chunk.length; });
    }
    outgoing.writeHead(response.statusCode, response.headers);
    response.pipe(outgoing);
  });
  upstream.on("error", () => { outgoing.writeHead(502); outgoing.end(); });
  upstream.end();
});
proxy.listen(0, "127.0.0.1");
await once(proxy, "listening");
const origin = `http://127.0.0.1:${proxy.address().port}`;
let tested;
let phase = "opening the previous release";
const responses = [];
try {
  tested = await session(origin);
  tested.page.on("response", response => {
    if (response.status() >= 400) responses.push(`${response.status()} ${new URL(response.url()).pathname}`);
  });
  tested.load = async () => {
    await tested.page.locator(`${shape}[data-instances-json]`).waitFor({ timeout: 60000 });
    await sleep(5000);
  };
  await tested.open();
  const initial = await tested.snap();
  await tested.box(95, 320);
  const document = await tested.until(now => now.length === initial.length + 1, 15000);
  assert.ok(document, "Previous build did not commit a box");
  phase = "reopening the previous document";
  await tested.reload();
  assert.deepEqual(await tested.snap(), document);
  current = next;
  if (requireRetained) {
    const paths = [...previousEntry.matchAll(/(?:src|href)="([^"]+)"/gu)].map(match => match[1]).filter(path => previousPrefix && path.startsWith(previousPrefix));
    assert.ok(paths.length, "Previous entry has no versioned URLs");
    for (const path of paths) {
      const expected = await fetch(previous.origin + path), retained = await fetch(origin + path);
      assert.equal(expected.status, 200);
      assert.equal(retained.status, 200, "Retained release could not serve " + path);
      assert.deepEqual(new Uint8Array(await retained.arrayBuffer()), new Uint8Array(await expected.arrayBuffer()));
    }
  }
  phase = "opening the native-packed release";
  await tested.reload();
  assert.deepEqual(await tested.snap(), document, "Native-packed CAD did not open the saved document");
  await tested.box(125, 345);
  const edited = await tested.until(now => now.length === document.length + 1, 15000);
  assert.ok(edited, "Native-packed CAD could not edit the opened document");
  phase = "reopening the edited document";
  await tested.reload();
  assert.deepEqual(await tested.snap(), edited);
  assert.equal(await tested.stopped(), null);
  console.log(`Same-origin upgrade preserved ${document.length} exact objects, then edited and reopened ${edited.length}`);
  console.log("Split part transfers " + JSON.stringify(transfers));
} catch (error) {
  const boot = await tested?.page.locator("#semio-loader, #semio-boot").allTextContents().catch(() => []);
  console.error(JSON.stringify({ phase, boot, responses: responses.slice(-12), messages: tested?.logs.slice(-12) }));
  throw error;
} finally {
  await tested?.close();
  await close();
  for (const server of [proxy, previous.server, next.server]) {
    server.closeAllConnections();
    server.close();
  }
}
