import assert from "node:assert/strict";
import { mkdtemp, mkdir, rm, symlink, unlink, writeFile } from "node:fs/promises";
import { request } from "node:http";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const generated = join(import.meta.dirname, "..", "🗑️generated"); await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "managed-host-"));
const get = (origin: string, path: string) => new Promise<{ status: number | undefined; body: string }>((done, fail) => {
  const url = new URL(origin); const req = request({ host: url.hostname, port: url.port, path }, res => { const chunks: Buffer[] = []; res.on("data", chunk => chunks.push(chunk)); res.on("end", () => done({ status: res.statusCode, body: Buffer.concat(chunks).toString() })); }); req.on("error", fail); req.end();
});
try {
  const old = join(work, "old"), next = join(work, "next"), current = join(work, "current");
  await mkdir(join(old, ".git"), { recursive: true }); await mkdir(join(old, "assets")); await mkdir(next);
  await writeFile(join(old, ".git", "config"), "private"); await writeFile(join(old, "index.html"), "old"); await writeFile(join(old, "404.html"), "missing"); await writeFile(join(old, "assets", "ok.js"), "asset");
  await writeFile(join(work, "outside"), "outside"); await writeFile(join(next, "index.html"), "new"); await symlink(join(work, "outside"), join(old, "escape")); await symlink(old, current);
  const first = await serveStaticSite(current);
  try {
    assert.deepEqual(await get(first.origin, "/"), { status: 200, body: "old" });
    assert.deepEqual(await get(first.origin, "/assets/ok.js"), { status: 200, body: "asset" });
    for (const path of ["/.git/config", "/%2egit/config", "/.GIT/config", "/%2e%2e%2foutside", "/assets/../index.html", "/%5c.git%5cconfig", "/escape"]) assert.deepEqual(await get(first.origin, path), { status: 404, body: "missing" }, path);
    assert.equal((await get(first.origin, "/%")).status, 400);
    assert.deepEqual(await get(first.origin, "/absent"), { status: 404, body: "missing" });
  } finally { await closeStaticSite(first.server); }
  await unlink(current); await symlink(next, current); const second = await serveStaticSite(current);
  try { assert.deepEqual(await get(second.origin, "/"), { status: 200, body: "new" }); } finally { await closeStaticSite(second.server); }
  console.log("PASS: managed host refuses metadata, traversal and descendant symlinks; root links and 404 behavior work");
} finally { await rm(work, { recursive: true, force: true }); }
