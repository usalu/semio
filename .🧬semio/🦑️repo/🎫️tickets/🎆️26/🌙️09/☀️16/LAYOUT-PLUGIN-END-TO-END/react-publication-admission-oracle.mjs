/** 🧪 Validate the neutral publication-admission cases with Bun's HTTP and hashing implementations. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./react-publication-admission-cases.json", import.meta.url), "utf8"));
const paths = ["root", "worker", "module"];
const sha256 = value => new Bun.CryptoHasher("sha256").update(value).digest("hex");
const proof = '{"core.wasm":"frozen"}';
const expected = sha256(proof);
let redirection;
let requests = [];
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const path = new URL(request.url).pathname.slice(1);
    requests.push(path);
    if (path === redirection) return new Response(null, { status: 302, headers: { Location: "/redirect-target" } });
    return new Response("published");
  },
});
try {
  for (const test of cases) {
    requests = [];
    redirection = test.redirect;
    let reason = "Layout module proof digest mismatch";
    const bytes = test.proof === "replacement" ? proof + "\n" : proof;
    if (sha256(bytes) === expected) {
      reason = "Worker digest mismatch";
      for (const path of paths) {
        try {
          const response = await fetch(new URL(path, server.url), { redirect: "error", signal: AbortSignal.timeout(1000) });
          await response.bytes();
        } catch {
          reason = "HTTP Error 302";
          break;
        }
      }
    }
    assert.equal(reason, test.reason, test.name);
    assert.equal(Boolean(requests.length), test.requests, test.name);
    assert.ok(!requests.includes("redirect-target"), test.name);
  }
} finally {
  await server.stop();
}
console.log(`${cases.length} publication admission cases matched Bun HTTP and SHA-256`);
