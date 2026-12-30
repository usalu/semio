/** 🧪️ Runs real journey CLI refusal paths against a local Pages manifest with no browser launch. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { spawn } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const runner = "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs";
const output = await mkdtemp(fileURLToPath(new URL("./🗑️generated/journey-pin-", import.meta.url)));
const version = "a".repeat(64);
let kind = "preview", requests = 0;
const server = createServer((request, response) => {
  if (request.url !== "/semio-release.json") return response.writeHead(404).end();
  requests++;
  response.writeHead(200, { "Content-Type": "application/json" }).end(JSON.stringify({
    schema: "semio.release/v1", kind, version, entry: "assets/entry-A.js",
  }));
});
try {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = `http://127.0.0.1:${server.address().port}/`;
  const run = async (label, journey, pin, blank = true) => {
    const target = join(output, label);
    const child = spawn("repo", ["tools", "exec", "--light", "node", "--", runner,
      "--serve", origin, "--locale", "en", "--output", target, "--journey", journey, "--release-version", pin, ...(blank ? ["--blank-start"] : []),
    ], { stdio: "ignore" });
    assert.equal((await once(child, "exit"))[0], 1);
    const report = JSON.parse(await readFile(join(target, "journeys-report.json"), "utf8"));
    assert.deepEqual(report.journeys, []);
    assert.equal(report.browserVersion, undefined);
    return report.failure;
  };
  assert.match(await run("unknown", "toString", version), /Unknown journey/u);
  assert.equal(requests, 0);
  assert.match(await run("missing-blank", "tabHandover", version, false), /requires --release-version and --blank-start/u);
  assert.equal(requests, 0);
  assert.match(await run("preview", "tabHandover", version), /production release/u);
  kind = "release";
  assert.match(await run("wrong", "tabHandover", "b".repeat(64)), /version changed/u);
  assert.equal(requests, 2);
  console.log("Journey CLI rejected unknown, missing blank-start, preview and wrong-version input before launch.");
} finally {
  server.close();
  await rm(output, { recursive: true, force: true });
}
