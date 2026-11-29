import { mkdir, writeFile, rm } from "node:fs/promises";
import { createServer as createSocket } from "node:net";
import { dirname, join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const ticket = dirname(fileURLToPath(import.meta.url));
const workspace = resolve(ticket, "../../../../../../..");
const configFile = join(workspace, "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts");
const probe = join(ticket, "🗑️generated", "staffage-watch-probe");
const changeProbe = join(probe, "change.mjs");
const probeUrl = `/@fs${changeProbe}`;
const browserPath = "/staffage-watch-live";
const mode = process.argv[2] ?? "default";
const ignoredRoots = [join(workspace, ".cache"), join(workspace, ".🧬semio/🦑️repo/🎫️tickets")];
const ignored = (file) => ignoredRoots.some((root) => file === root || file.startsWith(`${root}/`));
const watch = {
  ...(mode === "ignored" ? { ignored } : {}),
  ...(mode === "node" ? { useFsEvents: false, usePolling: false } : {}),
  ...(mode === "fsevents" ? { useFsEvents: true } : {}),
};

const host = "127.0.0.1";
const socket = createSocket();
await new Promise((ready, reject) => socket.once("error", reject).listen(0, host, ready));
const { port } = socket.address();
await new Promise((done, reject) => socket.close(error => error ? reject(error) : done()));
const server = await createServer({
  configFile, mode: "prototype", server: { host, port, strictPort: true, watch },
  plugins: [{
    name: "staffage-watch-browser-fixture",
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        if (request.url !== browserPath) return next();
        response.setHeader("content-type", "text/html");
        response.end(`<script type="module">import "/@vite/client"; import "${encodeURI(probeUrl)}";</script>`);
      });
    },
  }],
});
const raw = new Map();
const delivered = new Map();
let browser;
const record = (map, file) => {
  const key = file.includes("staffage-watch-probe") ? "probe" : file.includes("/.cache/") ? "cache" : file.includes("/🎫️tickets/") ? "tickets" : "other";
  map.set(key, (map.get(key) ?? 0) + 1);
};
try {
  server.watcher.on("raw", (_event, file) => record(raw, file));
  server.watcher.on("all", (_event, file) => record(delivered, file));
  await server.listen();
  const css = await server.transformRequest("/🎨️.css");
  if (!css?.code) throw new Error("Staffage stylesheet did not transform");
  await mkdir(probe, { recursive: true });
  const source = (value) => `globalThis.staffageWatchMarker = "${value}"; import.meta.hot.accept();`;
  await writeFile(changeProbe, source("first"));
  if (!(await server.transformRequest(probeUrl))?.code.includes('"first"')) throw new Error("Probe module did not transform");
  let page;
  if (process.argv.includes("--browser")) {
    const { chromium } = await import("playwright");
    browser = await chromium.launch({ channel: "chrome", headless: true });
    page = await browser.newPage();
    page.on("pageerror", error => console.error(error.message));
    page.on("console", message => {
      if (message.type() === "error") console.error(message.text());
    });
    await page.goto(`http://${host}:${port}${browserPath}`);
    for (let attempt = 0; attempt < 100 && !server.ws.clients.size; attempt++) await wait(100);
    if (!server.ws.clients.size) throw new Error("The browser did not connect to Vite's HMR websocket");
    await page.waitForFunction(() => globalThis.staffageWatchMarker === "first");
  }
  await wait(1200);
  raw.clear();
  delivered.clear();
  const cpu = process.cpuUsage();
  const start = performance.now();
  await writeFile(changeProbe, source("second"));
  for (let batch = 0; batch < 10; batch++) {
    await Promise.all(Array.from({ length: 64 }, (_value, index) => writeFile(join(probe, `churn-${batch}-${index}.txt`), "probe")));
    await wait(70);
  }
  await wait(1000);
  const used = process.cpuUsage(cpu);
  const reloaded = (await server.transformRequest(probeUrl))?.code.includes('"second"');
  if (mode !== "ignored" && !reloaded) throw new Error("Vite transform cache was not invalidated after the source edit");
  await page?.waitForFunction(() => globalThis.staffageWatchMarker === "second", undefined, { timeout: 5000 });
  const watched = server.watcher.getWatched();
  const entries = Object.entries(watched);
  console.log(JSON.stringify({
    mode, address: server.httpServer.address(), root: server.config.root,
    useFsEvents: server.watcher.options.useFsEvents, usePolling: server.watcher.options.usePolling,
    elapsedMs: Math.round(performance.now() - start), cpuMs: Math.round((used.user + used.system) / 1000),
    watchedDirectories: entries.length, watchedChildren: entries.reduce((sum, [_directory, children]) => sum + children.length, 0),
    watchRoots: entries.filter(([directory]) => directory === workspace || directory.startsWith(join(workspace, ".cache")) || directory.startsWith(join(workspace, ".🧬semio"))).slice(0, 12).map(([directory, children]) => [directory, children.length]),
    reloaded, browserUpdated: page !== undefined,
    raw: Object.fromEntries(raw), delivered: Object.fromEntries(delivered),
  }));
} finally {
  await browser?.close();
  await server.close();
  await rm(probe, { recursive: true, force: true });
}
