/** 🌍️ Exercises the local Pages preview's HTTP variants through real loopback requests. */
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { request, type IncomingHttpHeaders } from "node:http";
import { join } from "node:path";
import { gunzipSync } from "fflate";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import cases from "./pages-preview-http.json" with { type: "json" };

function get(origin: string, method: string, accept: string) {
  return new Promise<{ status: number | undefined; headers: IncomingHttpHeaders; body: Buffer }>((done, failed) => {
    const client = request(origin, { method, headers: { "accept-encoding": accept } }, response => {
      const chunks: Buffer[] = [];
      response.on("data", chunk => chunks.push(chunk));
      response.once("error", failed);
      response.once("end", () => done({ status: response.statusCode, headers: response.headers, body: Buffer.concat(chunks) }));
    });
    client.once("error", failed);
    client.end();
  });
}

for (const row of cases) test(row.name, async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "h-"));
  try {
    await Promise.all([
      writeFile(join(work, "index.html"), cases[0].body),
      writeFile(join(work, "404.html"), cases.at(-1)!.body),
    ]);
    const { server, origin } = await serveStaticSite(work);
    try {
      const response = await get(origin + row.path, row.method, row.accept);
      expect(response.status).toBe(row.status);
      expect(response.headers["content-encoding"]).toBe(row.compressed ? "gzip" : undefined);
      expect(response.headers.vary).toBe("Accept-Encoding");
      const body = row.compressed && response.body.length ? gunzipSync(response.body) : response.body;
      expect(new TextDecoder().decode(body)).toBe(row.body);
    } finally {
      await closeStaticSite(server);
    }
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});

test("a disconnected download leaves the preview serving", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "h-"));
  try {
    await Promise.all([
      writeFile(join(work, "index.html"), cases[0].body),
      writeFile(join(work, "asset.bin"), Buffer.alloc(2 * 1024 * 1024)),
    ]);
    const { server, origin } = await serveStaticSite(work);
    try {
      await new Promise<void>((received, failed) => {
        const client = request(origin + "/asset.bin", response => {
          response.once("error", failed);
          response.once("data", () => { received(); client.destroy(); });
        });
        client.once("error", failed);
        client.end();
      });
      expect((await get(origin, "GET", "identity")).body.toString("utf8")).toBe(cases[0].body);
    } finally {
      await closeStaticSite(server);
    }
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});
