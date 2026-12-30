import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const [checkout, endpoint, evidence] = process.argv.slice(2);
const url = new URL(endpoint);
const canonical = "pdf.semio-tech.com";
const local = url.protocol === "http:" && url.hostname === "127.0.0.1" && url.port.length > 0;
const published = url.protocol === "https:" && url.hostname === canonical && url.port === "";
assert.ok((local || published) && url.pathname === "/" && !url.search && !url.hash && !url.username && !url.password);

const recorded = JSON.parse(await readFile(join(checkout, ".semio-pdf-pages.json"), "utf8"));
const original = Object.fromEntries(Object.entries(recorded).map(([asset, digest]) => [asset, String(digest).replace(/^retained:/u, "")]));
const configuration = await readFile(join(checkout, "CNAME"), "utf8");
assert.equal(configuration, canonical);
assert.equal(original.CNAME, createHash("sha256").update(canonical + "\n").digest("hex"));
const current = createHash("sha256").update(configuration).digest("hex");
const assets = Object.entries(original).map(([asset, digest]) => {
  const segments = asset.split("/");
  assert.ok(asset && segments.every(part => part && part !== "." && part !== ".." && !part.includes("\\") && !part.includes("\0")));
  assert.match(digest, /^[0-9a-f]{64}$/u);
  return { asset, route: segments.map(encodeURIComponent).join("/"), digest: asset === "CNAME" ? current : digest };
});
assets.push({ asset: "index.html", route: "", digest: original["index.html"] });
assert.equal(new Set(assets.map(row => row.route)).size, assets.length);

const mimeBySuffix = { html: "text/html", js: "text/javascript", css: "text/css", json: "application/json", wasm: "application/wasm", svg: "image/svg+xml" };
const results = [];
for (let offset = 0; offset < assets.length; offset += 6) {
  await Promise.all(assets.slice(offset, offset + 6).map(async row => {
    try {
      const expected = await lstat(join(checkout, row.asset));
      assert.ok(expected.isFile());
      const response = await fetch(new URL(row.route, url), {
        redirect: "manual", signal: AbortSignal.timeout(45_000),
        headers: { "Accept-Encoding": "identity" },
      });
      const type = response.headers.get("content-type")?.split(";", 1)[0] ?? null;
      const announced = response.headers.get("content-length");
      const hash = createHash("sha256");
      let bytes = 0;
      for await (const chunk of response.body ?? []) {
        bytes += chunk.byteLength;
        if (bytes > expected.size) throw Error("response exceeded sealed extent");
        hash.update(chunk);
      }
      const digest = hash.digest("hex");
      const mime = mimeBySuffix[row.asset.split(".").at(-1)];
      const mimeMatches = !mime || type === mime || (published && mime === "text/javascript" && type === "application/javascript");
      const pass = response.status === 200 && bytes === expected.size && digest === row.digest
        && (!local || Number(announced) === expected.size) && mimeMatches;
      results.push({ ...row, status: response.status, type, bytes, pass, actualSha256: digest });
    } catch (error) {
      results.push({ ...row, pass: false, error: String(error) });
    }
  }));
}
const failed = results.filter(row => !row.pass);
const report = {
  source: url.origin, pass: failed.length === 0, routes: results.length, projectedAssets: assets.length - 1,
  bytes: results.filter(row => row.route && row.pass).reduce((total, row) => total + row.bytes, 0),
  configuration: { path: "CNAME", originalSha256: original.CNAME, currentSha256: current },
  failed,
};
if (evidence) {
  await writeFile(evidence, JSON.stringify({ ...report, results }, null, 2) + "\n");
}
console.log(JSON.stringify(report, null, 2));
process.exitCode = report.pass ? 0 : 1;
