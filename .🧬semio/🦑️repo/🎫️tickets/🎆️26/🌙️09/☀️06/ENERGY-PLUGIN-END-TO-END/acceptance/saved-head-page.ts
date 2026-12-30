import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {join} from "node:path";

const site = process.argv[2];
if (!site) throw new Error("Provide an existing Energy site");
const {outputs} = await Bun.build({entrypoints: [join(import.meta.dir, "saved-head-reader.ts")], target: "browser", minify: false});
const module = await outputs[0]?.text();
if (module === undefined) throw new Error("The browser reader did not build");
const origin = await serveStaticSite(site);
const page = '<!doctype html><html lang="en"><meta charset="utf-8"><title>Energy saved-head proof</title><h1>Energy saved-head proof</h1><pre><output>Reading archive authorities…</output></pre><script type="module" src="/__head-proof.js"></script></html>';
const server = Bun.serve({hostname:"127.0.0.1", port:0, fetch(request) {
  const incoming = new URL(request.url);
  if (incoming.pathname === "/__head-proof") return new Response(page, {headers: {"content-type": "text/html; charset=utf-8", "cache-control": "no-store"}});
  if (incoming.pathname === "/__head-proof.js") return new Response(module, {headers: {"content-type": "text/javascript"}});
  return fetch(new URL(incoming.pathname + incoming.search, origin.url), {method: request.method});
}});
console.log(server.url.href);
