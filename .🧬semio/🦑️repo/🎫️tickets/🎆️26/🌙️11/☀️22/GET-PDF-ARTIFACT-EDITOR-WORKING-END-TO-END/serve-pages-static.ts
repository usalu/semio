import assert from "node:assert/strict";
import type { BigIntStats } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { join } from "node:path";

const deploymentRecord = ".semio-pdf-pages.json";

function publicPath(name: string) {
  return name === ".nojekyll" || name.toLowerCase() !== "readme.md" && name.split("/").every(part =>
    part.length > 0 && !part.startsWith(".") && !/[\\:\u0000-\u001f]/u.test(part));
}

async function entry(path: string) {
  try { return await lstat(path, { bigint: true }); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
}

function fileFingerprint(entry: BigIntStats) {
  return [entry.dev, entry.ino, entry.size, entry.mtimeNs, entry.ctimeNs].join(":");
}

/** 🗺️ Determines the paths this local Pages origin owns. */
async function inventory(root: string) {
  const assets = new Map<string, string>();
  const add = (name: string) => {
    const key = name.normalize("NFC");
    if (assets.has(key)) throw Error("Duplicate static preview asset");
    assets.set(key, join(root, ...name.split("/")));
  };
  const manifest = join(root, deploymentRecord);
  const marker = await entry(manifest);
  if (marker || await entry(join(root, ".git"))) {
    if (!marker?.isFile()) throw Error("The checkout requires a regular deployment inventory");
    const declared: unknown = JSON.parse(await readFile(manifest, "utf8"));
    if (!declared || typeof declared !== "object" || Array.isArray(declared)) throw Error("Invalid deployment inventory");
    for (const [name, digest] of Object.entries(declared)) {
      if (!publicPath(name) || typeof digest !== "string" || !/^(?:retained:)?[a-f0-9]{64}$/u.test(digest)) throw Error("Invalid deployment inventory entry");
      add(name);
    }
  } else {
    const collect = async (prefix: string) => {
      for (const item of await readdir(join(root, prefix), { withFileTypes: true })) {
        const name = prefix + item.name;
        if (!publicPath(name)) continue;
        if (item.isDirectory()) await collect(name + "/");
        else if (item.isFile()) add(name);
      }
    };
    await collect("");
  }
  return new Map(await Promise.all([...assets].map(async ([name, path]) => {
    const stamp = await entry(path);
    if (!stamp?.isFile()) throw Error("Expected a complete preview inventory");
    return [name, { path, stamp: fileFingerprint(stamp) }] as const;
  })));
}

/** 🏠️ Serves release files at a loopback address while preserving their content types and byte lengths. */
export async function servePagesStatic(path: string, port = 0) {
  const root = await realpath(path);
  const assets = await inventory(root);
  assert(assets.has("index.html"), "A static PDF build is required");
  return Bun.serve({
    hostname: "127.0.0.1",
    port,
    async fetch(request) {
      if (request.method !== "GET" && request.method !== "HEAD") {
        return new Response(null, { status: 405, headers: { Allow: "GET, HEAD" } });
      }
      let name: string;
      try { name = decodeURIComponent(new URL(request.url).pathname).slice(1).normalize("NFC"); }
      catch { return new Response(null, { status: 400 }); }
      const admitted = assets.get(name || "index.html");
      if (!admitted) return new Response(null, { status: 404 });
      const selected = await entry(admitted.path);
      if (!selected?.isFile()) return new Response(null, { status: 404 });
      if (fileFingerprint(selected) !== admitted.stamp) return new Response(null, { status: 409 });
      const physical = await realpath(admitted.path).catch(() => undefined);
      if (physical?.normalize("NFC") !== admitted.path.normalize("NFC")) return new Response(null, { status: 404 });
      const asset = Bun.file(admitted.path);
      return new Response(request.method === "HEAD" ? null : asset, {
        headers: { "Content-Type": asset.type, "Content-Length": String(asset.size) },
      });
    },
  });
}

if (import.meta.main) {
  const [site, suppliedPort] = process.argv.slice(2);
  const port = Number(suppliedPort ?? "0");
  if (!site || !Number.isSafeInteger(port) || port < 0 || port > 65_535) {
    throw new Error("Usage: serve-pages-static.ts <site directory> [port]");
  }
  const server = await servePagesStatic(site, port);
  console.log(server.url.href);
}
