/** 🧪️ Tests an offline worker over a read-only overlay of the served prototype. */
import { createServer, get } from "node:http";
import { readFileSync, readdirSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { staticOfflineRegistrationV1, staticOfflineWorkerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs";

const root = fileURLToPath(new URL("🗑️generated/site-prototype/", import.meta.url));
const files = directory => readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? files(join(directory, entry.name)) : [join(directory, entry.name)]);
const identity = JSON.parse(readFileSync(join(root, "site-release.json"), "utf8"));
const served = await fetch("http://127.0.0.1:6082/site-release.json").then(response => response.json());
if (identity.profile !== "prototype" || served.artifact !== identity.artifact) throw new Error("overlay inventory does not match the served prototype");
const registration = staticOfflineRegistrationV1("/offline-worker.js", "[data-semio-os-ready]");
const describe = (path, body) => ({ path, bytes: body.length, sha256: createHash("sha256").update(body).digest("hex") });
const assets = files(root).filter(path => relative(root, path) !== "site-release.json").map(path => {
  const name = relative(root, path).replaceAll("\\", "/");
  const bytes = readFileSync(path);
  const body = name === "index.html" ? Buffer.from(bytes.toString("utf8").replace("</body>", '<script type="module" src="/offline-register.js"></script></body>')) : bytes;
  return describe("/" + name.split("/").map(encodeURIComponent).join("/"), body);
});
assets.push(describe("/offline-register.js", Buffer.from(registration)));
const worker = staticOfflineWorkerV1(assets, "overlay-probe");
const server = createServer((request, response) => {
  if (request.url === "/offline-worker.js" || request.url === "/offline-register.js") {
    response.writeHead(200, { "content-type": "text/javascript" }); response.end(request.url === "/offline-worker.js" ? worker : registration); return;
  }
  get("http://127.0.0.1:6082" + request.url, upstream => {
    if (request.url === "/" || request.url === "/index.html") {
      const chunks = []; upstream.on("data", chunk => chunks.push(chunk)); upstream.on("end", () => {
        const html = Buffer.concat(chunks).toString("utf8").replace("</body>", '<script type="module" src="/offline-register.js"></script></body>');
        response.writeHead(upstream.statusCode ?? 500, { "content-type": "text/html; charset=utf-8" }); response.end(html);
      });
    } else { response.writeHead(upstream.statusCode ?? 500, upstream.headers); upstream.pipe(response); }
  }).on("error", error => { response.writeHead(502); response.end(String(error)); });
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
process.env.SEMIO_PROBE_URL = `http://127.0.0.1:${server.address().port}/`;
try {
  const { journey, runJourney } = await import("./🐍️journey-lib.mjs");
  const { offlineFreshNavigation } = await import("./🐍️journeys-offline.mjs");
  const engineName = process.env.SEMIO_OFFLINE_ENGINE ?? "chromium";
  let report;
  if (engineName === "chromium") report = await journey("note-offline-reload-overlay", offlineFreshNavigation);
  else {
    if (!["firefox", "webkit"].includes(engineName)) throw new Error("unknown browser engine");
    const engine = (await import("playwright"))[engineName];
    const testRoot = mkdtempSync(fileURLToPath(new URL("./🗑️generated/offline-browser-", import.meta.url)));
    const isolatedHome = engineName === "firefox" && process.platform === "darwin" ? join(testRoot, "home") : undefined;
    let browser;
    try {
      if (isolatedHome) mkdirSync(isolatedHome);
      browser = await engine.launch({ headless: true, ...(isolatedHome ? { env: { ...process.env, CFFIXED_USER_HOME: isolatedHome } } : {}) });
      report = await runJourney(browser, `note-offline-reload-${engineName}`, offlineFreshNavigation, { context: { permissions: [] } });
    } finally {
      await browser?.close();
      if (isolatedHome) execFileSync("/bin/chmod", ["-R", "-P", "-N", isolatedHome]);
      rmSync(testRoot, { recursive: true, force: true });
    }
  }
  process.exitCode = report.failed || !report.passed || report.faults.length ? 1 : 0;
} finally { await new Promise(resolve => server.close(resolve)); }
