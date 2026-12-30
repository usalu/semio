/** 🧪️ Exercises the loopback release-fixture server using neutral HTTP cases. */
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { request } from "node:http";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { startLowpolyStatic } from "./lowpoly-static.ts";
import fixture from "./lowpoly-static-fixture.json";

function getRaw(port: number, path: string, method: "GET" | "HEAD", acceptEncoding: string) {
  return new Promise<{status: number | undefined; headers: Record<string, string | string[] | undefined>; body: Buffer}>((resolve, reject) => {
    const req = request({ host: "127.0.0.1", port, path, method, headers: { "accept-encoding": acceptEncoding } }, res => {
      const parts: Buffer[] = [];
      res.on("data", bytes => parts.push(bytes));
      res.on("end", () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(parts) }));
      res.on("error", reject);
    });
    req.on("error", reject);
    req.end();
  });
}

test("the release candidate server negotiates transport encoding and preserves packed resource bytes", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "static-case-"));
  const doc = fixture.document.text.repeat(8);
  const bytes = Buffer.from(fixture.compressedPart.bytes);
  const write = (name: string, body: string | Buffer) => writeFile(join(dir, name), body);
  let stop: (() => void) | undefined;
  try {
    await Promise.all([write("index.html", doc), write("fixture.json", fixture.data.text),
      write("fixture.gz.part", bytes), write("404.html", fixture.missing.text)]);
    const server = startLowpolyStatic(dir, 0);
    stop = () => server.stop(true);
    const port = server.port!;
    const index = await getRaw(port, fixture.document.path, "GET", "br, gzip");
    expect(index.status).toBe(200);
    expect(index.headers["content-type"]).toContain(fixture.document.type);
    expect(index.headers["content-encoding"]).toBe(fixture.document.encoding);
    expect(index.headers.vary).toBe("Accept-Encoding");
    expect(gunzipSync(index.body).toString()).toBe(doc);
    const data = await getRaw(port, fixture.data.path, "GET", "gzip;q=0, *;q=1");
    expect(data.headers["content-type"]).toContain(fixture.data.type);
    expect(data.headers["content-encoding"]).toBeUndefined();
    expect(data.body.toString()).toBe(fixture.data.text);
    const head = await getRaw(port, fixture.data.path, "HEAD", "gzip");
    expect(head.headers["content-encoding"]).toBe(fixture.data.encoding);
    expect(head.body.length).toBe(0);
    const packed = await getRaw(port, fixture.compressedPart.path, "GET", "gzip");
    expect(packed.headers["content-encoding"]).toBeUndefined();
    expect(packed.body).toEqual(bytes);
    const missing = await getRaw(port, fixture.missing.path, "GET", "gzip");
    expect(missing.status).toBe(fixture.missing.status);
    expect(missing.body.toString()).toBe(fixture.missing.text);
  } finally {
    stop?.();
    await rm(dir, { recursive: true });
  }
});
