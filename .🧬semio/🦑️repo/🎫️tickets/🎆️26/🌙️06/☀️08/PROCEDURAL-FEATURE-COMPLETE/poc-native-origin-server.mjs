import { createReadStream } from "node:fs";
import { realpath, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve } from "node:path";
import { resolveNativeOriginRequestV1 } from "./native-origin-routing.mjs";

const mime = new Map([
  [".html", "text/html; charset=utf-8"], [".js", "text/javascript; charset=utf-8"],
  [".mjs", "text/javascript; charset=utf-8"], [".css", "text/css; charset=utf-8"],
  [".json", "application/json; charset=utf-8"], [".wasm", "application/wasm"],
  [".svg", "image/svg+xml"], [".png", "image/png"], [".woff2", "font/woff2"],
]);

const regularFile = async (path) => {
  if (await realpath(path).catch(() => undefined) !== path) return undefined;
  const entry = await stat(path).catch(() => undefined);
  return entry?.isFile() ? entry : undefined;
};

/** 🛟 Serves the exact stage and optional Pages parent in one disposable loopback origin. */
export async function openNativeOriginV1({ root, pagesRoot, mount }, transfer) {
  const stage = await realpath(root);
  const parent = pagesRoot === null ? null : await realpath(pagesRoot);
  const routing = { root: stage, pagesRoot: parent, mount };
  const server = createServer(async (request, response) => {
    let target;
    try {
      target = resolveNativeOriginRequestV1(routing, request.url?.split("?", 1)[0]);
    } catch {
      response.writeHead(403).end();
      return;
    }
    try {
      const path = resolve(target.directory, target.file);
      const file = await regularFile(path);
      const served = file ? path : resolve(target.directory, "404.html");
      const content = file ?? await regularFile(served);
      if (!content) {
        response.writeHead(404).end();
        return;
      }
      response.writeHead(file ? 200 : 404, {
        "Content-Type": mime.get(extname(served)) ?? "application/octet-stream",
        "Content-Length": content.size,
      });
      if (request.method === "HEAD") {
        response.end();
        return;
      }
      if (file && target.componentScope === "stage") {
        response.once("finish", () => transfer.record(path, file.size, request.headers["x-semio-download"] === "1"));
      }
      const stream = createReadStream(served);
      stream.on("error", (error) => response.destroy(error));
      stream.pipe(response);
    } catch {
      response.destroy();
    }
  });
  await new Promise((ready, reject) => server.once("error", reject).listen(0, "127.0.0.1", ready));
  return {
    url: new URL(mount, `http://127.0.0.1:${server.address().port}`),
    async stageFile(pathname) {
      const target = resolveNativeOriginRequestV1(routing, pathname);
      if (target.componentScope !== "stage") return undefined;
      const path = resolve(stage, target.file);
      return await regularFile(path) ? path : undefined;
    },
    close: () => new Promise((done, reject) => server.close((error) => error ? reject(error) : done())),
  };
}
