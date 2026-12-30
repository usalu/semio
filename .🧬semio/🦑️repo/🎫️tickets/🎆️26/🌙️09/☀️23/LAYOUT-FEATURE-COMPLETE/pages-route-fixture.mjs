/** 🧪️ Feeds exact Pages responses to a browser in a test sandbox without network sockets. */
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";
import { browserBootRequirementsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📺️boot/🟦️.ts";

const mime = new Map([
  [".html", "text/html; charset=utf-8"], [".js", "application/javascript; charset=utf-8"], [".mjs", "application/javascript; charset=utf-8"],
  [".css", "text/css; charset=utf-8"], [".json", "application/json"], [".wasm", "application/wasm"], [".svg", "image/svg+xml"],
  [".png", "image/png"], [".ico", "image/x-icon"], [".woff2", "font/woff2"], [".woff", "font/woff"], [".ttf", "font/ttf"],
]);

export async function pagesRouteFixture(root) {
  const origin = "http://127.0.0.1:49153";
  const { files } = JSON.parse(await readFile(join(root, ".semio-site.json"), "utf8"));
  const roster = new Set([".semio-site.json", ...files.map(row => row.path)]);
  let requests = 0;
  const respond = async route => {
    const request = route.request();
    const url = new URL(request.url());
    if (url.protocol === "blob:" && url.origin === origin) return route.continue();
    if (url.origin !== origin) return route.abort("blockedbyclient");
    const method = request.method();
    if (method !== "GET" && method !== "HEAD") return route.fulfill({ status: 405 });
    let relative;
    try {
      relative = url.pathname === "/" ? "index.html" : url.pathname.slice(1).split("/").map(decodeURIComponent).join("/");
    } catch {
      return route.fulfill({ status: 400 });
    }
    const found = roster.has(relative);
    const path = found ? relative : "404.html";
    if (requests++ < 10 || !found || /(?:wasm|\bworker)/u.test(path) && requests < 70) console.log(JSON.stringify({ routed: relative, status: found ? 200 : 404 }));
    const contentType = mime.get(extname(path).toLowerCase()) ?? "application/octet-stream";
    try {
      if (process.env.SEMIO_PAGES_LAYOUT_CANVAS_BOOT === "1" && path === "index.html" && method === "GET") {
        const input = await readFile(join(root, path), "utf8");
        const oldBoot = "requirements:" + JSON.stringify(browserBootRequirementsV1("os", "react"));
        if (input.split(oldBoot).length !== 2) throw Error("The published boot declaration changed");
        const nextBoot = "requirements:" + JSON.stringify(browserBootRequirementsV1("layout", "react"));
        await route.fulfill({ status: 200, contentType, body: input.replace(oldBoot, nextBoot) });
      } else if (process.env.SEMIO_PAGES_LAYOUT_LEASE_WIRING === "1" && path === "assets/chunk-BR7bKS8m.js" && method === "GET") {
        const input = await readFile(join(root, path), "utf8");
        const call = /\(\{suppressedPluginIdsRef:([A-Za-z_$][\w$]*)\.suppressedPluginIdsRef,resolvedTargetViewState:/gu;
        if ([...input.matchAll(call)].length !== 1) throw Error("The published shell owner call changed");
        let body = input.replace(call, (_found, owner) => "({pluginOpInFlightRef:" + owner + ".pluginOpInFlightRef,suppressedPluginIdsRef:" + owner + ".suppressedPluginIdsRef,resolvedTargetViewState:");
        if (process.env.SEMIO_PAGES_LAYOUT_PANEL_WIRING === "1") {
          for (const [before, after] of [
            ["mft(A.current,Se.filter", "mft(A.current,je,Se.filter"],
            ["mft(O.current,Object.entries(Dt))", "mft(O.current,[Xe.pluginId,Xe.appId,Xe.instanceId].join(':'),Object.entries(Dt))"],
          ]) {
            if (body.split(before).length !== 2) throw Error("The published panel owner call changed");
            body = body.replace(before, after);
          }
        }
        await route.fulfill({ status: 200, contentType, body });
      } else {
        await route.fulfill({ status: found ? 200 : 404, contentType, ...(method === "HEAD" ? {} : { path: join(root, path) }) });
      }
    } catch (error) {
      console.error(String(error).slice(0, 1000));
      await route.abort().catch(() => {});
    }
  };
  return {
    origin,
    async attach(page) { await page.context().route("**/*", respond); },
  };
}
