/** 🌐️ Runs a URL-based witness against one isolated Pages candidate. */
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const [stage, driver, ...args] = process.argv.slice(2);
if (!stage || !driver || !/^[a-z0-9-]+\.mjs$/u.test(driver)) throw Error("A candidate directory and browser witness name are required");
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite } = await import(host);
const { server, origin } = await serveStaticSite(stage);
const here = dirname(fileURLToPath(import.meta.url));
const url = new URL("/?plugin=cad&role=editor&example=default", origin).href;
try {
  const child = Bun.spawn([process.execPath, resolve(here, driver), url, ...args], { stdout: "inherit", stderr: "inherit" });
  process.exitCode = await child.exited;
} finally {
  server.closeAllConnections();
  await new Promise(done => server.close(done));
}
