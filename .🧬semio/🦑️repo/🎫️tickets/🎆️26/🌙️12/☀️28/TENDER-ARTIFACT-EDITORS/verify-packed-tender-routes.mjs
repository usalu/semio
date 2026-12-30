import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { packedTenderFiles } from "./packed-tender-files.mjs";

const root = new URL("../../../../../../../", import.meta.url);
const { packStaticSite } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts", root));
const { serveStaticSite, closeStaticSite } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts", root));
const directory = await mkdtemp(fileURLToPath(new URL("🗑️generated/site-routes-", import.meta.url)));
const input = join(directory, "input");
const out = join(directory, "packed");
const descriptor = "🔌️plugin-modules/🧾️tender/🔣️.json";
const core = "🔌️plugin-modules/🧾️tender/core.wasm";
const policy = { stableRoots: [] };
const write = async (path, data) => {
  const full = join(input, path);
  await mkdir(dirname(full), { recursive: true });
  await writeFile(full, data);
};
let server;
try {
  await write("index.html", '<html><body><script type="module" src="/assets/main.js"></script></body></html>');
  await write("assets/main.js", 'console.log("app");');
  await write(descriptor, '{"pluginId":"tender"}');
  await write(core, new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]));
  const manifest = await packStaticSite({ source: input, out, versioned: policy, splitAboveBytes: 2 });
  const serving = await serveStaticSite(out);
  server = serving.server;
  const origin = new URL(serving.origin);
  assert.equal((await fetch(new URL(descriptor, origin))).status, 404);
  const files = await packedTenderFiles(origin, policy);
  assert.match((await files.fetchAsset("index.html")).url, /\/index\.html$/u);
  const response = await files.fetchAsset(descriptor);
  assert.ok(new URL(response.url).pathname.startsWith("/r/" + manifest.release + "/"));
  assert.deepEqual(await response.json(), { pluginId: "tender" });
  const packedCore = await files.fetchCore(core);
  assert.equal(packedCore.gzip, true);
  assert.equal(Buffer.from(await packedCore.response.arrayBuffer()).subarray(0, 3).toString("hex"), "1f8b08");
  console.log("The packed HTTP fixture exposes the release-qualified descriptor and split Wasm part");
} finally {
  if (server) await closeStaticSite(server);
  await rm(directory, { recursive: true, force: true });
}
