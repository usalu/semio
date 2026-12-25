#!/usr/bin/env bash
# usage: world-host-bench.sh [query…]   bundles world-host-bench.tsx and runs it in headless Chrome, one run per query like count=5000&shading=xray
set -e
here=$(cd "$(dirname "$0")" && pwd); root=$here; while [ ! -f "$root/CLAUDE.md" ]; do root=$(dirname "$root"); done
modules=$(ls -d "$root"/.cache/b/d/m/j/*/node_modules/esbuild | head -1); modules=${modules%/esbuild}
out=$(mktemp -d)
cd "$root"
NODE_PATH=$modules "$modules/.bin/esbuild" "${ENTRY:-$here/world-host-bench.tsx}" --bundle --outfile="$out/bench.js" --format=esm --jsx=automatic --minify --define:import.meta.vitest=false --define:process.env.NODE_ENV='"production"' '--external:node:*' --loader:.wasm=file --loader:.css=empty --loader:.svg=text --loader:.png=file --loader:.ttf=file --loader:.woff2=file --loader:.woff=file --log-level=error
printf '<!doctype html><meta charset="utf-8"><style>html,body{margin:0}#stage{width:1600px;height:1000px;position:relative}#stage>*{width:100%%;height:100%%}</style><div id="stage"></div><pre id="out">running</pre><script type="module" src="./bench.js"></script>' > "$out/bench.html"
cat > "$out/run.mjs" <<'JS'
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
const [out, ...queries] = process.argv.slice(2);
const shots = process.env.SHOTS;
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--use-angle=metal", "--allow-file-access-from-files", "--remote-debugging-port=0", "--window-size=1600,1100", `--user-data-dir=${out}/profile`, "about:blank"], { stdio: "ignore" });
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
let port;
for (let tries = 0; tries < 100 && !port; tries += 1) { await wait(100); try { port = readFileSync(`${out}/profile/DevToolsActivePort`, "utf8").split("\n")[0]; } catch {} }
for (const query of queries) {
  const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve) => (socket.onopen = resolve));
  let next = 0;
  const pending = new Map(), logs = [];
  socket.onmessage = ({ data }) => { const message = JSON.parse(data); if (message.id) pending.get(message.id)?.(message.result); else if (message.method === "Runtime.exceptionThrown") logs.push(message.params.exceptionDetails.exception?.description?.slice(0, 400)); };
  const send = (method, params = {}) => new Promise((resolve) => { pending.set(++next, resolve); socket.send(JSON.stringify({ id: next, method, params })); });
  await send("Runtime.enable");
  await send("Page.navigate", { url: `file://${out}/bench.html#${query}` });
  let text = "running";
  for (let tries = 0; tries < 300 && text.startsWith("running"); tries += 1) { await wait(1000); text = (await send("Runtime.evaluate", { expression: "document.getElementById('out')?.textContent ?? 'running'", returnByValue: true }))?.result?.value ?? "running"; }
  const heap = await send("Runtime.getHeapUsage");
  console.log(text, `\n  JS heap ${(heap.usedSize / 1048576).toFixed(0)} MB`, logs.length ? `\n  ${logs.slice(0, 3).join("\n  ")}` : "");
  if (shots) writeFileSync(`${shots}/bench-${query.replace(/[^a-z0-9]+/g, "-")}.png`, Buffer.from((await send("Page.captureScreenshot")).data, "base64"));
  await send("Page.close");
  socket.close();
}
chrome.kill();
JS
node "$out/run.mjs" "$out" "${@:-count=1000}"
sleep 1; rm -rf "$out" || true
