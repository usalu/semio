/** 🧊️ Serves a built course site and passes every other path, WebSockets included, to a local proctor: the light stack of the phone specs.
 * Usage: node course-static-stack.mjs <built directory> [port 6061] [proctor port 8791] [address 127.0.0.1] */
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer, request } from "node:http";
import { connect } from "node:net";
import { extname, join, resolve, sep } from "node:path";
const [root, port = "6061", proctor = "8791", address = "127.0.0.1"] = [resolve(process.argv[2]), process.argv[3], process.argv[4], process.argv[5]];
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".pdf": "application/pdf", ".mp4": "video/mp4", ".webp": "image/webp", ".png": "image/png", ".wasm": "application/wasm", ".ico": "image/x-icon", ".vtt": "text/vtt" };
const server = createServer((incoming, outgoing) => {
  let file = resolve(root, "." + decodeURIComponent(new URL(incoming.url, "http://localhost").pathname));
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, existsSync(join(file, "index.html")) ? "index.html" : "🌐️.html");
  if ((file === root || file.startsWith(root + sep)) && existsSync(file)) {
    const size = statSync(file).size, range = /^bytes=(\d+)-(\d*)$/u.exec(incoming.headers.range ?? "");
    const start = range ? Number(range[1]) : 0, end = range?.[2] ? Number(range[2]) : size - 1;
    outgoing.writeHead(range ? 206 : 200, { "content-type": types[extname(file)] ?? "application/octet-stream", "content-length": end - start + 1, "accept-ranges": "bytes", ...(range ? { "content-range": `bytes ${start}-${end}/${size}` } : {}) });
    return void createReadStream(file, { start, end }).pipe(outgoing);
  }
  const passed = request({ host: "127.0.0.1", port: proctor, path: incoming.url, method: incoming.method, headers: incoming.headers }, (answer) => { outgoing.writeHead(answer.statusCode, answer.headers); answer.pipe(outgoing); });
  passed.on("error", () => { outgoing.writeHead(502); outgoing.end(); });
  incoming.pipe(passed);
});
server.on("upgrade", (incoming, socket, head) => {
  const upstream = connect(Number(proctor), "127.0.0.1", () => {
    upstream.write(`${incoming.method} ${incoming.url} HTTP/1.1\r\n${incoming.rawHeaders.reduce((text, value, index) => text + (index % 2 ? `${value}\r\n` : `${value}: `), "")}\r\n`);
    upstream.write(head);
    socket.pipe(upstream).pipe(socket);
  });
  for (const end of [socket, upstream]) end.on("error", () => { socket.destroy(); upstream.destroy(); });
});
server.listen(Number(port), address, () => console.log(`course stack on http://${address}:${port}`));
