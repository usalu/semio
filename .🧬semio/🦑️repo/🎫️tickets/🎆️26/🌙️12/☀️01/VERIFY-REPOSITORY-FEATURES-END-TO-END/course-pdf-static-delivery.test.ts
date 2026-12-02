import { expect, test } from "bun:test";
import { createHash, randomBytes } from "node:crypto";
import { mkdtempSync, readFileSync, readdirSync } from "node:fs";
import { createServer } from "node:http";
import { join, resolve } from "node:path";
import inputs from "./course-pdf-digests.json" with { type: "json" };

const generated = join(import.meta.dirname, "🗑️generated");
const { courseAssignmentPdfsVitePlugin } = await import(resolve("🎓️teaching/🏛️architecture/📚️course/🏗️builder/🌐️vite/📖️assignments/🟦️.ts"));
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

test("the course static output hook writes all six real localized PDFs byte for byte", async () => {
  const secret = randomBytes(32).toString("hex");
  const files = new Map(Object.entries(inputs).map(([name, [file, digest]]) => {
    const bytes = readFileSync(join(generated, "course-pdf-private", file!));
    expect(sha256(bytes)).toBe(digest);
    return ["/pdfs/" + name, bytes] as const;
  }));
  const requested: string[] = [];
  const upstream = createServer((request, response) => {
    if (request.headers.authorization !== "Bearer " + secret) { response.writeHead(403).end(); return; }
    const bytes = files.get(request.url ?? "");
    if (!bytes) { response.writeHead(404).end(); return; }
    requested.push(request.url!);
    response.writeHead(200, { "content-type": "application/pdf", "content-length": bytes.length }).end(bytes);
  });
  await new Promise<void>(ready => upstream.listen(0, "127.0.0.1", ready));
  try {
    const address = upstream.address();
    if (!address || typeof address === "string") throw Error("Expected loopback server address");
    const endpoint = "http://127.0.0.1:" + address.port + "/pdfs";
    const environment = { SEMIO_VITE_RUNTIME_CHANNELS_V1: JSON.stringify([{ name: "course-assignment-pdfs", endpoint, secret }]) };
    const output = mkdtempSync(join(generated, "course-static-pdfs-"));
    const plugin = courseAssignmentPdfsVitePlugin(environment);
    await plugin.config?.({}, { command: "build", mode: "release" });
    await plugin.configResolved?.({ root: output, build: { outDir: "site" } } as never);
    await plugin.closeBundle?.();
    const directory = join(output, "site", "assignments");
    expect([...requested].sort()).toEqual([...files.keys()].sort());
    expect(readdirSync(directory).sort()).toEqual(Object.keys(inputs).sort());
    for (const [file, [, digest]] of Object.entries(inputs)) {
      expect(sha256(readFileSync(join(directory, file)))).toBe(digest);
    }
  } finally {
    await new Promise<void>(closed => { upstream.close(() => closed()); upstream.closeAllConnections(); });
  }
});
