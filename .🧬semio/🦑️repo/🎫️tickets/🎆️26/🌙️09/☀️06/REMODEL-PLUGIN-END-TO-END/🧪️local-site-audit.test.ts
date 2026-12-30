import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { gzipSync } from "node:zlib";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { auditLocalSiteV1, inspectLocalSiteV1 } from "./📜️audit-remodel-local-site.ts";
import { servePagesV1 } from "./📜️pages-server.mjs";
import { checkAuthoredSitePinsV1 } from "./🧪️remodel-live-journey/📜️authored-site-pins.mjs";
import fixture from "./🔣️local-site-audit.json" with { type: "json" };

const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const put = async (root: string, path: string, bytes: string | Uint8Array) => { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), bytes); };
async function roster(root: string, prefix = ""): Promise<{path: string; bytes: number; sha256: string}[]> {
  const rows = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const path = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isDirectory()) rows.push(...await roster(root, path));
    else if (path !== ".semio-site.json") { const bytes = await readFile(join(root, path)); rows.push({ path, bytes: bytes.length, sha256: hash(bytes) }); }
  }
  return rows.sort((a, b) => a.path.localeCompare(b.path));
}
async function setup(split: boolean) {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated/local-audit-")), source = join(root, "source"), candidate = join(root, "candidate"), native = join(root, "native.wasm");
  const original = Buffer.from(fixture.plainHex, "hex");
  await put(source, "index.html", '<html><body><script type="module" src="/assets/app.js"></script></body></html>');
  await put(source, "assets/app.js", "export {};");
  await put(source, fixture.core, gzipSync(original));
  await put(source, fixture.bridge, "export {};");
  await put(source, fixture.worker, "export {};");
  await writeFile(native, original);
  await packStaticSite({ source, out: candidate, splitAboveBytes: split ? 1 : 10000, partBytes: 11 });
  const receipt = Buffer.from(JSON.stringify({ version: 1, files: await roster(candidate) }));
  await writeFile(join(candidate, ".semio-site.json"), receipt);
  return { root, candidate, native, pin: hash(receipt) };
}

test("audits production direct and split local cores, and refuses candidate, part and native changes", async () => {
  for (const split of [false, true]) {
    const run = await setup(split);
    try {
      const result = await auditLocalSiteV1(run.candidate, run.pin, run.native);
      expect(result.core.format).toBe(split ? "split-gzip" : "gzip");
      expect(result.core.sha256).toBe(hash(Buffer.from(fixture.plainHex, "hex")));
      const firstPartDigest = hash(gzipSync(Buffer.from(fixture.plainHex, "hex")).subarray(0, 11));
      expect(result.core.recoveryPath).toBe(split ? `/semio-parts/${firstPartDigest}.gzpart` : "/" + fixture.core);
      expect(result.bridge.path).toBe(fixture.bridge);
      expect(result.workers.some(row => row.path === fixture.worker)).toBe(true);
      await expect(auditLocalSiteV1(run.candidate, "0".repeat(64), run.native)).rejects.toThrow();
      await put(run.candidate, "foreign.txt", "unexpected");
      await expect(auditLocalSiteV1(run.candidate, run.pin, run.native)).rejects.toThrow("roster");
      await rm(join(run.candidate, "foreign.txt"));
      await writeFile(run.native, "wrong");
      await expect(auditLocalSiteV1(run.candidate, run.pin, run.native)).rejects.toThrow();
      await writeFile(run.native, Buffer.from(fixture.plainHex, "hex"));
      const manifest = JSON.parse(await readFile(join(run.candidate, "semio-site.json"), "utf8"));
      if (split) {
        const oldManifest = await readFile(join(run.candidate, "semio-site.json"));
        const oldReceipt = await readFile(join(run.candidate, ".semio-site.json"));
        const old = manifest.files[0].sha256;
        manifest.files[0].sha256 = "f".repeat(64);
        await writeFile(join(run.candidate, "semio-site.json"), JSON.stringify(manifest));
        const changedReceipt = Buffer.from(JSON.stringify({ version: 1, files: await roster(run.candidate) }));
        await writeFile(join(run.candidate, ".semio-site.json"), changedReceipt);
        await expect(auditLocalSiteV1(run.candidate, hash(changedReceipt), run.native)).rejects.toThrow("Encoded core identity");
        manifest.files[0].sha256 = old;
        await writeFile(join(run.candidate, "semio-site.json"), oldManifest);
        await writeFile(join(run.candidate, ".semio-site.json"), oldReceipt);
      }
      const victim = split ? decodeURIComponent(manifest.files[0].parts[0].path.slice(1)) : fixture.core;
      await writeFile(join(run.candidate, victim), "damaged");
      await expect(auditLocalSiteV1(run.candidate, run.pin, run.native)).rejects.toThrow();
      if (split) {
        const changedReceipt = Buffer.from(JSON.stringify({ version: 1, files: await roster(run.candidate) }));
        await writeFile(join(run.candidate, ".semio-site.json"), changedReceipt);
        await expect(auditLocalSiteV1(run.candidate, hash(changedReceipt), run.native)).rejects.toThrow("Part differs");
      }
    } finally { await rm(run.root, { recursive: true, force: true }); }
  }
});

test("the verified static site supplies its receipt and checks the exact core and script responses", async () => {
  for (const split of [false, true]) {
    const run = await setup(split);
    try {
      const { audit, files } = await inspectLocalSiteV1(run.candidate, run.pin, run.native);
      const control = new AbortController();
      const server = servePagesV1(run.candidate, 0, { files, fault: (error: Error) => control.abort(error) });
      try {
        expect((await checkAuthoredSitePinsV1(server.url.href, audit)).version).toBe(1);
        const part = await fetch(new URL(audit.core.recoveryPath, server.url));
        expect(part.status).toBe(200);
        expect(part.headers.get("content-type")).toBe("application/octet-stream");
        const observed = Buffer.from(await part.arrayBuffer());
        const pin = files.find(file => file.path === audit.core.recoveryPath.slice(1));
        expect(observed.length).toBe(pin?.bytes ?? -1);
        expect(Buffer.from(await crypto.subtle.digest("SHA-256", observed)).toString("hex")).toBe(pin?.sha256 ?? "");
        const script = "/assets/app.js", original = await readFile(join(run.candidate, script));
        await writeFile(join(run.candidate, script), Buffer.alloc(original.length, 120));
        expect((await fetch(new URL(script, server.url))).status).toBe(409);
        await writeFile(join(run.candidate, script), original);
        expect(await auditLocalSiteV1(run.candidate, run.pin, run.native)).toEqual(audit);
        expect(control.signal.reason.message).toMatch("assets/app.js");
      } finally { await server.stop(true); }
    } finally { await rm(run.root, { recursive: true, force: true }); }
  }
});
