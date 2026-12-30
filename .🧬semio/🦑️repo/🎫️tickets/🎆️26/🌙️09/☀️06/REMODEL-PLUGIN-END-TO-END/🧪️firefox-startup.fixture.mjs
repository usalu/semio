import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.argv[2]);
const entrypoint = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🌍️browser/🧭️session/🚪️page.ts");
const built = await Bun.build({
  entrypoints: [entrypoint], target: "browser", define: { "process.env.NODE_ENV": '"production"' },
  plugins: [{ name: "browser-test-url-ports", setup(build) {
    build.onResolve({ filter: /^(node:)?url$/u }, () => ({ path: "node-url", namespace: "fixture" }));
    build.onResolve({ filter: /\?url$/u }, () => ({ path: "asset-url", namespace: "fixture" }));
    build.onLoad({ filter: /^node-url$/u, namespace: "fixture" }, () => ({ contents: "export const fileURLToPath = String; export const pathToFileURL = (path) => new URL(path, 'file://');", loader: "js" }));
    build.onLoad({ filter: /^asset-url$/u, namespace: "fixture" }, () => ({ contents: "export default '';", loader: "js" }));
  } }],
});
if (!built.success) throw new AggregateError(built.logs, "Startup fixture bundle failed");
const fixture = "var __promiseAll = (values) => Promise.all(values);\n" + await built.outputs[0].text();
const checks = String.raw`
const assert = (condition, message) => { if (!condition) throw new Error(message); };
const until = async (value) => {
  const deadline = Date.now() + 12000;
  while (Date.now() < deadline) {
    const result = value();
    if (result) return result;
    await new Promise(resolve => setTimeout(resolve, 50));
  }
  throw new Error("Startup test timed out");
};
try {
  await import("/fixture.js");
  const key = sessionStorage.getItem("startup-key");
  const phase = sessionStorage.getItem("startup-phase");
  if (phase === null) {
    const first = await harness.start();
    assert(first.role === "editor" && first.view.activeId === first.key, "Initial saved drawing was not attached");
    sessionStorage.setItem("startup-key", first.key);
    sessionStorage.setItem("startup-phase", "loading");
    location.reload();
  } else if (phase === "loading") {
    harness.beginDelayed();
    const cover = await until(() => document.querySelector("[data-semio-starting-cover]"));
    const progress = cover.querySelector("progress");
    assert(progress.value === 2 && progress.max === 5, "Startup progress was not forwarded");
    cover.querySelector("[data-semio-starting-cancel]").click();
    const stopped = await harness.finishDelayed();
    assert(stopped.aborted && stopped.result.opened === null && stopped.view.shown && stopped.calls.some(([kind]) => kind === "destroy"), "Late load survived cancellation");
    sessionStorage.setItem("startup-phase", "reopening");
    location.reload();
  } else {
    const restored = await harness.start();
    assert(restored.key === key && restored.view.activeId === key && restored.role === "editor" && restored.calls.some(([kind, source]) => kind === "load" && source === "empty drawing"), "The saved drawing could not be reopened");
    document.body.textContent = "PASS saved startup, 2/5 progress, cancelled late load, exact stored drawing reopened";
    document.body.setAttribute("data-semio-os-ready", "");
  }
} catch (error) {
  document.body.textContent = String(error);
  console.error(error);
}
`;
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const { pathname } = new URL(request.url);
  if (pathname === "/fixture.js") return new Response(fixture, { headers: { "content-type": "text/javascript" } });
  if (pathname === "/checks.js") return new Response(checks, { headers: { "content-type": "text/javascript" } });
  return new Response('<!doctype html><title>Saved document startup</title><script type="module" src="/checks.js"></script>', { headers: { "content-type": "text/html" } });
} });
try {
  const args = [process.execPath, resolve(import.meta.dir, "🧪️firefox-smoke.mjs"), "/Applications/Firefox.app/Contents/MacOS/firefox", server.url.href, output, "0"];
  const env = { ...process.env, SEMIO_FIREFOX_CANONICAL_EXAMPLES: "0" };
  const child = Bun.spawn(args, { env, stdout: "inherit", stderr: "inherit" });
  if (await child.exited !== 0) throw new Error("Firefox startup diagnostic failed");
  const report = JSON.parse(await readFile(resolve(output, "report.json"), "utf8"));
  if (!report.passed || !report.page?.text.startsWith("PASS saved startup")) throw new Error("Startup result is missing from Firefox’s page");
  console.log(`Firefox ${report.version} ${report.page.text}`);
} finally { await server.stop(true); }
