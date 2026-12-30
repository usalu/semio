/** 🔒️ Verifies the zoom journey refuses mismatched served bytes before browser launch. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const journey = join(here, "draw-zoom-detail-journey-dec30.mjs");
const version = "a".repeat(64), wasm = "b".repeat(64);
const digest = body => createHash("sha256").update(body).digest("hex");
const receiptPath = "/🔌️plugin-modules/🖍️draw/🧾️receipt.json";
let manifest = { schema: "semio.release/v1", kind: "preview", version, entry: "assets/entry.js" };
let seen = [];
const server = createServer((request, response) => {
  const path = decodeURIComponent(new URL(request.url, "http://127.0.0.1").pathname);
  seen.push(path);
  const bytes = path === "/semio-release.json" ? manifest : path === receiptPath ? { wasmSha256: "c".repeat(64) } : null;
  response.writeHead(bytes ? 200 : 404, { "Content-Type": "application/json" }).end(bytes ? JSON.stringify(bytes) : "");
});
try {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = `http://127.0.0.1:${server.address().port}/`;
  const run = async (sha, pattern, requests, mode = []) => {
    seen = [];
    const child = spawn("repo", ["tools", "exec", "--light", "node", "--", journey,
      origin, "en", join(here, "🗑️generated", "zoom-pin-control"), wasm, version, sha, ...mode], { stdio: ["ignore", "pipe", "pipe"] });
    let text = "";
    child.stdout.on("data", bytes => { text += bytes; });
    child.stderr.on("data", bytes => { text += bytes; });
    assert.equal((await once(child, "close"))[0], 1, text);
    assert.match(text, pattern);
    assert.doesNotMatch(text, /browserType\.launch/);
    assert.deepEqual(seen, requests);
  };
  await run(digest(JSON.stringify(manifest)), /production release/, ["/semio-release.json"]);
  manifest = { ...manifest, kind: "release" };
  await run("d".repeat(64), /manifest.*(?:SHA-256|digest)/i, ["/semio-release.json"]);
  await run(digest(JSON.stringify(manifest)), /served Draw component mismatch/, ["/semio-release.json", receiptPath]);
  await run(digest(JSON.stringify(manifest)), /served Draw component mismatch/, ["/semio-release.json", receiptPath], ["--display-scale-only"]);
  console.log("The zoom journey refused the preview, altered manifest digest, and wrong Wasm receipt before browser launch.");
} finally {
  server.close();
}
