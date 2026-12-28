import { expect, test } from "bun:test";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./preview-http-fixture.json" with { type: "json" };
import { runPreview } from "./serve.ts";

const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));

test("preview serves the HTTP fixture with an allocated port and negotiated gzip", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "preview-test-"));
  const stop = new AbortController();
  let ready!: (origin: string) => void;
  const originReady = new Promise<string>(resolve => { ready = resolve; });
  try {
    await writeFile(join(root, "index.html"), fixture.html);
    await writeFile(join(root, "test.wasm"), Buffer.from(fixture.wasm));
    await writeFile(join(root, "404.html"), fixture.missing);
    const running = runPreview(root, 0, stop.signal, ready);
    try {
      const origin = await originReady;
      expect(Number(new URL(origin).port)).toBeGreaterThan(0);
      const html = await fetch(origin + "/", { headers: { "Accept-Encoding": "identity" } });
      expect(html.status).toBe(200);
      expect(html.headers.get("content-type")).toContain("text/html");
      expect(await html.text()).toBe(fixture.html);
      const wasm = await fetch(origin + "/test.wasm", { headers: { "Accept-Encoding": "gzip" } });
      expect(wasm.status).toBe(200);
      expect(wasm.headers.get("content-type")).toBe("application/wasm");
      expect(wasm.headers.get("content-encoding")).toBe("gzip");
      expect([...new Uint8Array(await wasm.arrayBuffer())]).toEqual(fixture.wasm);
      const identity = await fetch(origin + "/test.wasm", { headers: { "Accept-Encoding": "gzip;q=0" } });
      expect(identity.headers.get("content-encoding")).toBeNull();
      expect([...new Uint8Array(await identity.arrayBuffer())]).toEqual(fixture.wasm);
      const missing = await fetch(origin + "/no/deep/link");
      expect(missing.status).toBe(404);
      expect(await missing.text()).toBe(fixture.missing);
    } finally {
      stop.abort();
      await running;
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
