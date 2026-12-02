import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { createServer, request } from "node:http";
import { extname, join } from "node:path";
import { pipeline } from "node:stream";

const [appArg = "6086", previewArg = "6095"] = process.argv.slice(2);
const [appPort, port] = [appArg, previewArg].map(Number);
if ([appPort, port].some(value => !Number.isInteger(value) || value < 1 || value > 65535) || port === appPort) {
  throw new Error("Provide two distinct local ports");
}

const root = join(import.meta.dirname, "..", "🗑️generated", "fem-preview");
const types = { ".wasm": "application/wasm", ".js": "text/javascript", ".json": "application/json" };
const traceExports = process.env.FEM_PREVIEW_EXPORT_TRACE === "1";
const forceIdleTurns = Number(process.env.FEM_PREVIEW_FORCE_IDLE_TURNS ?? 0);
const forceOnlyModalReturn = process.env.FEM_PREVIEW_FORCE_IDLE_MODAL_RETURN === "1";
if (!Number.isSafeInteger(forceIdleTurns) || forceIdleTurns < 0 || forceIdleTurns > 4096) {
  throw new Error("Provide an idle-turn diagnostic limit between 0 and 4096");
}

createServer(async (incoming, response) => {
  let url, path;
  try {
    url = new URL(incoming.url, `http://127.0.0.1:${port}`);
    path = url.pathname.split("/").map(segment => decodeURIComponent(segment));
  } catch {
    response.writeHead(400).end();
    return;
  }
  const [, namespace, group, ...segments] = path;
  const stagedModule = namespace === "🔌️plugin-modules" && (group === "🏗️fem" || group === "🧵️shard");
  if (stagedModule && segments.length && segments.every(segment => segment && segment !== "." && segment !== ".." && !/[\\/:\0]/.test(segment)) && (incoming.method === "GET" || incoming.method === "HEAD")) {
    const file = join(root, group, ...segments);
    const info = await stat(file).catch(() => undefined);
    if (info?.isFile()) {
      let bridge;
      if ((traceExports || forceIdleTurns) && group === "🏗️fem" && segments.join("/") === "🌉️bridge.js") {
        let source = await readFile(file, "utf8");
        if (traceExports) {
          const entry = "const entry = { seq: seq++";
          if (!source.includes(entry)) return response.writeHead(500).end("Guest trace recorder entry not found");
          source = source.replace(entry, 'if (side === "import") return run.apply(target, args); ' + entry);
        }
        if (forceIdleTurns) {
          const entry = "return { ...result, nextWake:";
          if (!source.includes(entry)) return response.writeHead(500).end("Guest poll return not found");
          const arm = forceOnlyModalReturn ? `
            if (commandPage?.cursor.pageIndex === 0) {
              const text = new TextDecoder().decode(commandPage.bytes);
              if (/fem[23]d-results/.test(text) && text.includes("setResultDisplay") && text.includes("modal") && ++diagnosticModalCommands === 2) {
                diagnosticIdleTurns = ${forceIdleTurns};
              }
            }` : `if (commandPage) diagnosticIdleTurns = ${forceIdleTurns};`;
          source = "let diagnosticIdleTurns = 0;\nlet diagnosticModalCommands = 0;\n" + source.replace(entry, `
            ${arm}
            if (diagnosticIdleTurns > 0 && result.status?.tag === "idle") {
              diagnosticIdleTurns--;
              result = { ...result, status: { tag: "more-work" } };
            }
            ${entry}`);
        }
        bridge = Buffer.from(source);
      }
      response.writeHead(200, {
        "content-type": types[extname(file)] ?? "application/octet-stream",
        "content-length": bridge?.length ?? info.size,
        "cache-control": "no-store",
        "cross-origin-resource-policy": "same-origin",
      });
      if (incoming.method === "HEAD") response.end();
      else if (bridge) response.end(bridge);
      else pipeline(createReadStream(file), response, () => {});
      return;
    }
  }

  const upstream = request({
    hostname: "127.0.0.1",
    port: appPort,
    path: url.pathname + url.search,
    method: incoming.method,
    headers: { ...incoming.headers, host: `127.0.0.1:${appPort}` },
  }, reply => {
    response.writeHead(reply.statusCode, reply.headers);
    pipeline(reply, response, () => {});
  });
  upstream.on("error", () => {
    if (!response.headersSent) response.writeHead(502);
    response.end();
  });
  pipeline(incoming, upstream, () => {});
}).listen(port, "127.0.0.1", () => console.log(`FEM preview at http://127.0.0.1:${port}/`));
