import assert from "node:assert/strict";
import { join } from "node:path";

const root = join(import.meta.dir, "🗑️generated");
const generation = "aligned16-v3-release";
const assetRoot = join(root, generation + "-web");
const source = await Bun.file(join(root, generation + "-proof.json")).json();
const web = await Bun.file(join(root, generation + "-web-proof.json")).json();
assert.equal(source.candidate, "aligned16-v3");
assert.equal(web.candidate, source.candidate);
assert.equal(source.port, 6195);
assert.equal(web.port, source.port);
assert.equal(web.receiptSha256, source.receiptSha256);
assert.equal(web.artifactSha256, source.artifactSha256);
const sha256 = async (value: ReadableStream<Uint8Array>) => {
  const sha = new Bun.CryptoHasher("sha256");
  for await (const chunk of value) sha.update(chunk);
  return sha.digest("hex");
};
assert.equal(await sha256(Bun.file(source.receipt).stream()), source.receiptSha256);
assert.equal(await sha256(Bun.file(source.artifact).stream()), source.artifactSha256);
const prefix = "semio_hub_raster_component";
const names = [".js", ".core.wasm", ".core2.wasm", ".core3.wasm"].map(suffix => prefix + suffix);
assert.deepEqual(web.assets.map((asset: { name: string })=>asset.name), names);
const online = !process.argv.includes("--offline");
const url = new URL("http://127.0.0.1:6195/?plugin=raster&example=demo");
for (const asset of web.assets) {
  const file = Bun.file(join(assetRoot, asset.name));
  assert.equal(file.size, asset.bytes, "Held asset size changed " + asset.name);
  assert.equal(await sha256(file.stream()), asset.sha256, "Held verified asset changed " + asset.name);
  if (!online) continue;
  const response = await fetch(new URL("/🔌️plugin-modules/🖨️raster/" + asset.name, url), {
    redirect: "error", signal: AbortSignal.timeout(10000),
  });
  assert(response.ok && response.body, "Verified asset is unavailable " + asset.name);
  assert.equal(await sha256(response.body), asset.sha256, "Served asset differs from the browser proof " + asset.name);
}
if (online) {
  const response = await fetch(url, {redirect:"error", signal:AbortSignal.timeout(6000)});
  assert(response.ok && (await response.text()).includes('type="module"'), "React preview is not operational");
}
console.log("Verified V3 raw artifact, receipt and four " + (online ? "served" : "held") + " web files", url.href);
