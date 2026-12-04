import assert from "node:assert/strict";
import { mkdir, mkdtemp, rename, symlink, unlink, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { createServer as createPortReservation } from "node:net";
import { createServer } from "vite";
import { semioAgentBridgeRendezvousVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🛰️agent-bridge-rendezvous/🟦️.ts";
import { semioSourceFreshnessVitePlugins } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts";

const fixture = await Bun.file(new URL("./vite-dependency-image-fixture.json", import.meta.url)).json();
const sandbox = await mkdtemp(fileURLToPath(new URL("./🗑️generated/vite-image-", import.meta.url)));
const packagePath = image => join(sandbox, ".cache", image, "node_modules", fixture.package);
for (const image of fixture.images) {
  const pkg = packagePath(image.id);
  await mkdir(pkg, { recursive: true });
  await writeFile(join(pkg, "package.json"), JSON.stringify({ name: fixture.package, type: "module", version: "1.0.0" }));
  await writeFile(join(pkg, "style.css"), image.css);
}
const imageModules = id => join(sandbox, ".cache", id, "node_modules");
const modules = join(sandbox, "node_modules");
await symlink(imageModules(fixture.images[0].id), modules, process.platform === "win32" ? "junction" : "dir");
await writeFile(join(sandbox, "index.html"), '<html><body><script type="module" src="/entry.ts"></script></body></html>');
await writeFile(join(sandbox, "entry.ts"), 'import "' + fixture.package + '/style.css";\n');

const reservation = createPortReservation();
await new Promise(resolve => reservation.listen(0, "127.0.0.1", resolve));
const port = reservation.address().port;
await new Promise(resolve => reservation.close(resolve));
const rendezvousRoot = join(sandbox, ".cache", "rendezvous");
const session = join(rendezvousRoot, "sessions", `${process.pid}.json`);
const server = await createServer({ configFile: false, root: sandbox, cacheDir: join(sandbox, ".vite"), logLevel: "silent",
  optimizeDeps: { noDiscovery: true, include: [] },
  server: { host: "127.0.0.1", port, strictPort: true, hmr: false, watch: null },
  plugins: [...semioSourceFreshnessVitePlugins({ repoRoot: sandbox }),
    semioAgentBridgeRendezvousVitePlugin({ shellKind: "react", rendezvousRoot })],
});
try {
  await server.listen();
  const origin = "http://127.0.0.1:" + server.httpServer.address().port;
  const js = path => fetch(origin + path, { headers: { accept: "application/javascript" } });
  const first = await (await js("/entry.ts")).text();
  const imported = first.match(/import\s+["']([^"']+style\.css[^"']*)["']/u)?.[1];
  assert.ok(imported, first.slice(0, 300));
  const css = await (await js(imported)).text();
  assert.ok(css.includes(fixture.images[0].css), css.slice(0, 300));

  await rename(modules, join(sandbox, "previous-node-modules"));
  await symlink(imageModules(fixture.images[1].id), modules, process.platform === "win32" ? "junction" : "dir");
  await unlink(join(packagePath(fixture.images[0].id), "style.css"));

  assert.equal(await Bun.file(join(modules, fixture.package, "style.css")).text(), fixture.images[1].css);
  const document = () => fetch(origin, { headers: { accept: "text/html" } });
  let response = await document();
  const firstDocumentStatus = response.status;
  const deadline = performance.now() + 15_000;
  while (response?.status !== 200 && performance.now() < deadline) {
    await Bun.sleep(125);
    response = await document().catch(() => undefined);
  }
  assert.equal(response?.status, 200, "the current dependency image gets a new document");
  assert.equal((await Bun.file(session).json()).pid, process.pid, "the agent bridge still sees the replacement server");
  const next = await (await js("/entry.ts")).text();
  const nextImport = next.match(/import\s+["']([^"']+style\.css[^"']*)["']/u)?.[1];
  const nextCss = nextImport ? await (await js(nextImport)).text() : "";
  console.log(JSON.stringify({ imported, nextImport, firstDocumentStatus, nextHasNewStyles: nextCss.includes(fixture.images[1].css) }));
  assert.ok(nextCss.includes(fixture.images[1].css), "the first new document resolves the newly mounted stylesheet");
} finally {
  await server.close();
}
assert.equal(await Bun.file(session).exists(), false, "closing the replacement retires its own session");
