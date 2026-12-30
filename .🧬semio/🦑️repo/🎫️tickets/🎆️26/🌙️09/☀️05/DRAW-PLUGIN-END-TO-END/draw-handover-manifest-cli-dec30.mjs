/** 🔒️ Runs the real handover CLI against a same-version manifest with different bytes. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const runner = "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs";
const output = fileURLToPath(new URL("./🗑️generated/handover-pin-control/", import.meta.url));
const version = "a".repeat(64), expected = "b".repeat(64);
let requests = 0;
const server = createServer((request, response) => {
  if (request.url !== "/semio-release.json") return response.writeHead(404).end();
  requests++;
  response.writeHead(200, { "Content-Type": "application/json" }).end(JSON.stringify({
    schema: "semio.release/v1", kind: "release", version, entry: "assets/entry.js",
  }));
});
try {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const child = spawn("repo", ["tools", "exec", "--light", "node", "--", runner,
    "--serve", `http://127.0.0.1:${server.address().port}/`, "--locale", "en", "--output", output,
    "--journey", "tabHandover", "--release-version", version, "--manifest-sha256", expected, "--blank-start"],
    { stdio: ["ignore", "pipe", "pipe"] });
  let text = "";
  child.stdout.on("data", data => { text += data; });
  child.stderr.on("data", data => { text += data; });
  assert.equal((await once(child, "close"))[0], 1, text);
  assert.match(text, /Draw release manifest SHA-256 changed/);
  assert.doesNotMatch(text, /browserType\.launch/);
  assert.equal(requests, 1);
  console.log("The real handover CLI refused a changed manifest before opening a browser.");
} finally {
  server.close();
}
