/** 🖥️ Serves a private Pages candidate while browser journeys acquire their own memory capacity. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [candidate, ...rest] = process.argv.slice(2);
assert.ok(candidate && rest.length === 0, "Pass exactly one private Pages candidate");
const root = resolve(candidate);
const receipt = JSON.parse(await readFile(join(root, ".semio-site.json"), "utf8"));
assert.ok(receipt.files.some(({ path }) => path === "index.html"), "Expected a Pages candidate receipt");
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
const host = await serveStaticSite(root);
try {
  assert.match(host.origin, /^http:\/\/127\.0\.0\.1:\d+$/u);
  console.log(`Private Layout URL ${host.origin}/?plugin=layout&example=demo`);
  if (!controller.signal.aborted) {
    await new Promise(finish => controller.signal.addEventListener("abort", finish, { once: true }));
  }
} finally {
  host.server.closeAllConnections();
  await new Promise(finish => host.server.close(finish));
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
