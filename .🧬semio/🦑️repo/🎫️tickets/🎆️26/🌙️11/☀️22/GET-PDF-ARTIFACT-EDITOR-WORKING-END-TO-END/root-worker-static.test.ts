import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { servePagesStatic } from "./serve-pages-static";
import { rootWorkerEntry, ROOT_WORKER_PATH } from "./root-worker-entry.mjs";
const ticket = fileURLToPath(new URL(".", import.meta.url));
const dir = await mkdtemp(join(ticket, "🗑️generated", "root-worker-test-"));
let server: ReturnType<typeof Bun.serve> | undefined;
try {
  await mkdir(join(dir, "assets"));
  await writeFile(join(dir, "index.html"), "<!doctype html>");
  await writeFile(join(dir, "assets", "worker.js"), "self.addEventListener('fetch',()=>{});\n");
  await writeFile(join(dir, ROOT_WORKER_PATH.slice(1)), rootWorkerEntry("http://127.0.0.1", "/assets/worker.js", new Set(["/assets/worker.js"])));
  server = await servePagesStatic(dir);
  const root = new URL(ROOT_WORKER_PATH, server.url);
  const response = await fetch(root);
  assert.equal(response.status, 200);
  assert.match(response.headers.get("content-type") ?? "", /(?:java|ecma)script/i);
  assert.equal(response.headers.get("service-worker-allowed"), null);
  assert.equal(new URL(".", root).pathname, "/");
  assert.equal(await response.text(), 'import "/assets/worker.js";\n');
  const worker = await fetch(new URL("/assets/worker.js", server.url));
  assert.equal(worker.status, 200);
  assert.match(worker.headers.get("content-type") ?? "", /(?:java|ecma)script/i);
  console.log("Root entry and same-origin module served as JavaScript; root script directory is / without an override header.");
} finally { server?.stop(true); await rm(dir, { recursive: true, force: true }); }
