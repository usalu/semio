import { createServer } from "node:http";
import { extname } from "node:path";
import { createGzip } from "node:zlib";
import { readSealedBimPagesCandidateV1 } from "../pages-install.ts";
import { parseRange } from "./range.mjs";

const types = { ".html":"text/html; charset=utf-8", ".js":"application/javascript; charset=utf-8", ".mjs":"application/javascript; charset=utf-8", ".css":"text/css; charset=utf-8", ".json":"application/json; charset=utf-8", ".svg":"image/svg+xml", ".wasm":"application/wasm", ".ttf":"font/ttf", ".otf":"font/otf", ".woff":"font/woff", ".woff2":"font/woff2", ".png":"image/png", ".jpg":"image/jpeg", ".ico":"image/vnd.microsoft.icon", ".glb":"model/gltf-binary", ".txt":"text/plain; charset=utf-8", ".md":"text/markdown; charset=utf-8" };

const compressible = /^(text\/|application\/(javascript|json|wasm)|image\/svg)/u;
function acceptsGzip(header = "") {
  const weights = new Map();
  for (const item of header.toLowerCase().split(",")) { const [encoding, ...parameters] = item.split(";").map(value => value.trim()); const parameter = parameters.find(value => /^q\s*=/u.test(value)); const weight = parameter?.slice(parameter.indexOf("=") + 1).trim() ?? "1"; weights.set(encoding, /^(?:0(?:\.\d{0,3})?|1(?:\.0{0,3})?)$/u.test(weight) ? Number(weight) : 0); }
  return (weights.get("gzip") ?? weights.get("*") ?? 0) > 0;
}

/** 🌐 Hosts only verified logical files from a pinned, unpublished candidate. */
export async function serveCompactCandidateV1(candidate, pin, signal) {
  const { view } = await readSealedBimPagesCandidateV1(candidate, pin, signal);
  const entries = new Map(view.entries.map(entry => [entry.path, entry]));
  const server = createServer(async (request, response) => {
    let handle;
    const stream = (options, gzip = false) => { const source = handle.createReadStream({ ...options, autoClose:true }); const output = gzip ? source.pipe(createGzip({level:6})) : source; response.once("close", () => { source.destroy(); output.destroy(); }); source.on("error", () => response.destroy()); output.on("error", () => response.destroy()); output.pipe(response); handle = undefined; };
    try {
      signal?.throwIfAborted();
      const raw = (request.url ?? "").split(/[?#]/u, 1)[0], path = decodeURIComponent(raw), parts = path.slice(1).split("/");
      if (!path.startsWith("/") || /[\\\u0000-\u001f]/u.test(path) || parts.some((part, i) => part === "." || part === ".." || part.toLowerCase() === ".git" || !part && i !== parts.length - 1)) throw Error("Invalid path");
      if (!parts.at(-1)) parts[parts.length - 1] = "index.html";
      const logical = parts.join("/"), entry = entries.get(logical);
      if (!entry || !["GET", "HEAD"].includes(request.method)) throw Error("Unknown path");
      const opened = await view.openFile(logical);
      handle = opened.handle;
      if (opened.bytes !== entry.bytes || opened.sha256 !== entry.sha256) { await handle.close(); throw Error("Changed content"); }
      const headers = { "content-type": types[extname(logical)] ?? "application/octet-stream", "cache-control":"max-age=600", etag: '"' + entry.sha256 + '"', "accept-ranges":"bytes" };
      if (request.headers["if-none-match"] === headers.etag) { await handle.close(); response.writeHead(304, headers).end(); return; }
      const part = request.method === "GET" && !request.headers["if-range"] && request.headers.range && parseRange(request.headers.range, entry.bytes);
      if (part?.unsatisfiable) { await handle.close(); response.writeHead(416,{...headers,"content-range":`bytes */${entry.bytes}`,"content-length":"0"}).end(); return; }
      if (part) { response.writeHead(206,{...headers,"content-range":`bytes ${part.start}-${part.end}/${entry.bytes}`,"content-length":String(part.end-part.start+1)}); stream({start:part.start,end:part.end}); return; }
      const gzip = entry.bytes > 0 && compressible.test(headers["content-type"]) && acceptsGzip(request.headers["accept-encoding"]);
      if (gzip) { headers["content-encoding"] = "gzip"; headers.vary = "Accept-Encoding"; }
      else headers["content-length"] = String(entry.bytes);
      response.writeHead(200,headers);
      if (request.method === "HEAD" || entry.bytes === 0) { await handle.close(); response.end(); return; }
      stream({}, gzip);
    } catch { await handle?.close().catch(() => {}); if (!response.headersSent) response.writeHead(404).end("not found"); else response.destroy(); }
  });
  await new Promise((resolve,reject) => { server.once("error",reject); server.listen(0,"127.0.0.1",resolve); });
  const abort = () => server.closeAllConnections();
  signal?.addEventListener("abort", abort, { once:true });
  const close = () => new Promise((resolve,reject) => { signal?.removeEventListener("abort", abort); server.close(error => error && error.code !== "ERR_SERVER_NOT_RUNNING" ? reject(error) : resolve()); server.closeAllConnections(); });
  return { origin: `http://127.0.0.1:${server.address().port}`, server, close };
}
