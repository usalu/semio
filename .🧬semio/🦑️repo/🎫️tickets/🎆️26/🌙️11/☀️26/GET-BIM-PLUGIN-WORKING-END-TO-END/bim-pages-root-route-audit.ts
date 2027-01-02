import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { browserReceiptUrlV1, siteReleaseV1 } from "./bim-site-route.mjs";
import { readPinnedReleaseV1 } from "./site/release.mjs";

type FileRecord = { path: string; bytes: number; sha256: string };
type Baseline = { head: string; root: string; files: FileRecord[] };

const [baselinePath, baselinePin] = Bun.argv.slice(2);
assert.match(baselinePin ?? "", /^[0-9a-f]{64}$/u);
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const baselineBytes = await Bun.file(baselinePath).bytes();
assert.equal(sha256(baselineBytes), baselinePin);
const baseline: Baseline = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(baselineBytes));
const expected = new Map(baseline.files.map(file => [file.path, file]));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const scratch = await mkdtemp(join(generated, "root-route-"));
const server = Bun.spawn([process.execPath, fileURLToPath(new URL("./site/pages-server.mjs", import.meta.url)), baseline.root, "0", join(scratch, "requests")], { stdout: "pipe", stderr: "inherit" });

try {
  const ready = server.stdout.getReader();
  const startup = await Promise.race([ready.read(), Bun.sleep(5000).then(() => { throw Error("Pages shape host did not start"); })]);
  const port = /^pages .* on ([0-9]+) at /u.exec(new TextDecoder().decode(startup.value))?.[1];
  assert.ok(port);
  const local = new URL("http://127.0.0.1:" + port);
  const request = (path: string, method = "GET") => fetch(new URL(path, local), { method, redirect: "error", headers: { "accept-encoding": "identity" }, signal: AbortSignal.timeout(10000) });
  const read = async (path: string, url = "/" + path) => {
    const file = expected.get(path);
    assert.ok(file, path);
    const response = await request(url);
    assert.equal(response.status, 200, path);
    const bytes = new Uint8Array(await response.arrayBuffer());
    assert.equal(bytes.length, file.bytes, path);
    assert.equal(sha256(bytes), file.sha256, path);
    return bytes;
  };
  const decode = (bytes: Uint8Array) => new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const domain = decode(await read("CNAME")).trim();
  assert.equal(domain, "bim.semio-tech.com");
  const home = new URL("https://" + domain);
  const html = decode(await read("index.html", "/"));
  assert.match(html, /register\("\/storage-worker\.js", \{ scope: "\/" \}\)/u);
  assert.doesNotMatch(html, /name=["']semio-runtime-(?:base|assets)["']/u);
  await read("storage-worker.js");
  const release = readPinnedReleaseV1(await read("release.json"), expected.get("release.json")!.sha256, true);
  const runtime = await siteReleaseV1(local);
  assert.ok(release.trees.some((tree: string) => runtime.route.startsWith(tree)));
  const hostedReceipt = new URL(browserReceiptUrlV1(home, runtime.route));
  assert.equal(hostedReceipt.origin, home.origin);
  const packageFiles = ["🧾️receipt.json", "🛂️.descriptor.semio", "🔣️.json", "🌉️bridge.js", "semio_hub_bim_component.js", "semio_hub_bim_component.core2.wasm.gz.bin", "semio_hub_bim_component.core3.wasm.gz.bin"];
  const files = await Promise.all(packageFiles.map(file => read(runtime.route.slice(1) + file)));
  assert.equal(JSON.parse(decode(files[0])).semanticDescriptorSha256, sha256(files[1]));
  const core = runtime.route + "semio_hub_bim_component.core.wasm.gz.bin";
  const coreResponse = await request(core, "HEAD");
  assert.equal(coreResponse.status, 200);
  assert.equal(Number(coreResponse.headers.get("content-length")), expected.get(core.slice(1))?.bytes);
  const stale = await request("/🔌️plugin-modules/🏬️bim/🧾️receipt.json");
  assert.equal(stale.status, 404);
  await stale.body?.cancel();
  console.log(JSON.stringify({ baselinePin, head: baseline.head, installedRoot: baseline.root, customDomain: domain, moduleRoute: runtime.route, byteVerifiedFiles: packageFiles.length + 4, coreBytes: expected.get(core.slice(1))?.bytes }));
} finally {
  server.kill();
  await server.exited;
  await rm(scratch, { recursive: true, force: true });
}
