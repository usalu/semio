import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { publishedPageUrl } from "../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";

/** 🧵️ Two local hosts for the browser: the app page and the plugin host, both serving the same worker script. The page starts it at the address that the function of live gives and at the one of `shard-worker-stays-on-its-page-stage`, and shows which one the browser accepts. Ends by itself after 20 minutes. */
const file = "🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts", root = new URL("../../../../../../../../", import.meta.url), release = "r/0123456789abcdef", worker = "/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
const live = readFileSync(new URL(file, root), "utf8"), stage = readFileSync(`${homedir()}/.local/share/semio/shard-worker-stays-on-its-page-stage/tree/${file}`, "utf8");
const address = (text: string, origins: Record<string, string>): string => {
  const body = /export function shardWorkerUrl\([^{]*?\): string \{\n([\s\S]*?)\n\}/u.exec(text)![1]!;
  return new Function("publishedPageUrl", "stampShardWorkerDiagnostics", "SHARD_WORKER_URL", "origins", "base", body.replace("publishedPageUrl(SHARD_WORKER_URL)", "publishedPageUrl(SHARD_WORKER_URL, origins, base)"))(publishedPageUrl, (url: string) => url, worker, origins, "/") as string;
};
const script = (request: Request): Response => decodeURIComponent(new URL(request.url).pathname).endsWith(worker) ? new Response("postMessage('started from ' + self.location.origin)", { headers: { "Content-Type": "text/javascript", "Access-Control-Allow-Origin": "*" } }) : new Response("not found", { status: 404 });
const plugins = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: script });
const origins = { "/🔌️plugin-modules": `${plugins.url.origin}/${release}` }, asked = { live: address(live, origins), stage: address(stage, origins) };
const page = `<!doctype html><meta charset="utf-8"><title>Worker origin</title><h1>Worker origin</h1><pre id="out"></pre><script type="module">
const out = document.getElementById("out"), say = text => { out.textContent += text + "\\n"; };
say("page " + location.origin);
for (const [name, url] of Object.entries(${JSON.stringify(asked)})) say(name + " asks " + url + "\\n  -> " + await new Promise(done => {
  try { const worker = new Worker(url, { type: "module" }); worker.onmessage = event => done("STARTED: " + event.data); worker.onerror = event => done("FAILED: " + (event.message || "error event without a message")); setTimeout(() => done("SILENT after 4 s"), 4000); }
  catch (error) { done("REFUSED: " + error.name + ": " + error.message); }
}));
say("done");
</script>`;
const app = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: request => new URL(request.url).pathname === "/" ? new Response(page, { headers: { "Content-Type": "text/html" } }) : script(request) });
console.log(app.url.href, JSON.stringify(asked));
setTimeout(() => process.exit(0), 1_200_000);
