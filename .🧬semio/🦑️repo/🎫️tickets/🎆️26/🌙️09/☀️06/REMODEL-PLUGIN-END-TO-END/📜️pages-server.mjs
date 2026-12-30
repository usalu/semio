/** 🌐️ Serves local Pages files and can bind responses to the candidate receipt. */
import { createHash } from "node:crypto";
import { realpathSync } from "node:fs";
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";

/** 📎️ Opens an independent loopback listener for one Pages root. */
export function servePagesV1(folder, port = 0, { files, fault = () => {} } = {}) {
  const root = realpathSync(folder);
  const receipt = files === undefined ? undefined : new Map(files.map(entry => [entry.path, entry]));

  const serve = async (path, status) => {
    const pinned = receipt?.get(path);
    if (receipt && !pinned) return null;
    const physical = resolve(root, path);
    const owned = relative(root, physical);
    if (!owned || owned === ".." || owned.startsWith(".." + sep) || isAbsolute(owned)) return null;
    const file = Bun.file(physical);
    const contentType = /\.m?js$/u.test(path) ? "text/javascript" : file.type;
    if (!pinned) {
      return await file.exists() ? new Response(file, { status, headers: { "content-type": contentType } }) : null;
    }

    try {
      if (await realpath(physical) !== physical) throw new Error("redirected file");
      const bytes = await readFile(physical);
      if (bytes.length !== pinned.bytes || createHash("sha256").update(bytes).digest("hex") !== pinned.sha256) {
        throw new Error("receipt mismatch");
      }
      return new Response(bytes, { status, headers: { "content-type": contentType } });
    } catch (error) {
      fault(new Error(`Pages candidate file changed: ${path}`, { cause: error }));
      return new Response("Pages candidate file changed", { status: 409 });
    }
  };

  return Bun.serve({
    port,
    hostname: "127.0.0.1",
    async fetch(request) {
      let path;
      try { path = decodeURIComponent(new URL(request.url).pathname).slice(1); }
      catch { return new Response("Invalid path", { status: 400 }); }
      const index = path === "" || path.endsWith("/");
      const response = await serve(index ? path + "index.html" : path, 200);
      if (response !== null) return response;
      console.log(`404 /${path}`);
      return (await serve("404.html", 404)) ?? new Response("Not Found", { status: 404 });
    },
  });
}

if (import.meta.main) {
  const [folder, port = "0"] = process.argv.slice(2);
  const pin = process.env.SEMIO_SITE_RECEIPT_SHA256;
  let files;
  if (pin !== undefined) {
    const receipt = await readFile(resolve(folder, ".semio-site.json"));
    if (createHash("sha256").update(receipt).digest("hex") !== pin) throw new Error("Pages receipt differs from the accepted digest");
    ({ files } = JSON.parse(receipt));
    if (!Array.isArray(files)) throw new Error("Missing file inventory in the accepted Pages receipt");
  }
  const server = servePagesV1(folder, Number(port), {
    files,
    fault: error => console.error("PAGES_RECEIPT_FAULT", error.message),
  });
  console.log(`PAGES_ORIGIN ${server.url.href}`);
}
