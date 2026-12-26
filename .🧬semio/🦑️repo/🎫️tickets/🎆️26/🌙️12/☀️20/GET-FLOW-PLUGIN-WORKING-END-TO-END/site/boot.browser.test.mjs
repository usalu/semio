import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { test } from "node:test";
import { chromium } from "playwright";

const source = readFileSync(new URL("./boot.js", import.meta.url), "utf8");
const fixture = JSON.parse(readFileSync(new URL("./boot-cases.json", import.meta.url), "utf8"));
const paths = [...new Set(fixture.files.flatMap(({ parts }) => parts.map(({ path }) => path)))];

test("Chromium downloads in parallel, shows progress, and starts from cache on reload", { timeout: 20_000 }, async () => {
  const pending = new Map();
  const requested = [];
  const responses = {
    "/": ["text/html", '<body><script type="module" src="/boot.js"></script></body>'],
    "/boot.js": ["text/javascript", source.replace("/*SITE*/null", () => JSON.stringify({ ...fixture, entries: ["/app.js"] }))],
    "/app.js": ["text/javascript", 'document.body.append(Object.assign(document.createElement("main"), { textContent: "Flow ready" }));'],
  };
  const server = createServer((request, response) => {
    const entry = responses[request.url];
    if (entry) {
      response.writeHead(200, { "content-type": entry[0], "cache-control": "no-store" }).end(entry[1]);
    } else if (paths.includes(request.url)) {
      requested.push(request.url);
      pending.set(request.url, response);
    } else response.writeHead(404).end();
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  try {
    const browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    try {
      const page = await browser.newPage({ locale: "en-US" });
      await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: "domcontentloaded" });
      await page.getByRole("progressbar", { name: "Loading the program" }).waitFor({ timeout: 3_000 });
      const end = Date.now() + 3_000;
      while (pending.size < paths.length && Date.now() < end) await new Promise((resolve) => setTimeout(resolve, 10));
      assert.equal(pending.size, paths.length);
      await page.getByRole("button", { name: "Cancel download" }).click();
      await page.getByText("Download cancelled.").waitFor({ timeout: 3_000 });
      pending.clear();
      requested.length = 0;
      await page.getByRole("button", { name: "Try again" }).click();
      const retryEnd = Date.now() + 3_000;
      while (pending.size < paths.length && Date.now() < retryEnd) await new Promise((resolve) => setTimeout(resolve, 10));
      assert.equal(pending.size, paths.length);
      for (const response of pending.values()) response.end("OK");
      pending.clear();
      await page.getByText("Flow ready").waitFor({ timeout: 3_000 });
      assert.deepEqual(requested.toSorted(), paths.toSorted());
      await page.reload({ waitUntil: "domcontentloaded" });
      await page.getByText("Flow ready").waitFor({ timeout: 3_000 });
      assert.equal(requested.length, paths.length);
    } finally { await browser.close(); }
  } finally { server.closeAllConnections(); server.close(); }
});
