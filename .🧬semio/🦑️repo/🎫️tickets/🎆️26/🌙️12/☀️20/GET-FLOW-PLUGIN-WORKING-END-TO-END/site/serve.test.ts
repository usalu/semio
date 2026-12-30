import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { serveFlowSiteV1 } from "./serve.ts";

test("the acceptance origin serves only pinned publication bytes", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "serve-pinned-"));
  const names = { "index.html": "<p>Flow</p>", "404.html": "<p>Missing</p>", "🔌️.wasm": "pinned wasm" };
  const files = new Map(Object.entries(names).map(([path, text]) => [path, createHash("sha256").update(text).digest("hex")]));
  let server: Awaited<ReturnType<typeof serveFlowSiteV1>> | undefined;
  try {
    await Promise.all(Object.entries(names).map(([path, text]) => writeFile(join(root, path), text)));
    await writeFile(join(root, "unlisted.json"), '{"outside":true}');
    server = await serveFlowSiteV1(root, 0, files);
    const fetchSite = (path: string) => fetch(new URL(path, server!.origin));
    expect(await (await fetchSite("/")).text()).toBe(names["index.html"]);
    const wasm = await fetchSite("/🔌️.wasm");
    expect(wasm.headers.get("content-type")).toContain("application/wasm");
    expect(await wasm.text()).toBe(names["🔌️.wasm"]);
    const unlisted = await fetchSite("/unlisted.json");
    expect(unlisted.status).toBe(404);
    expect(await unlisted.text()).toBe(names["404.html"]);
    await writeFile(join(root, "🔌️.wasm"), "changed wasm");
    const changed = await fetchSite("/🔌️.wasm");
    expect(changed.status).toBe(500);
    expect(await changed.text()).toContain("differs from the publication receipt");
    await rm(join(root, "🔌️.wasm"));
    expect((await fetchSite("/🔌️.wasm")).status).toBe(500);
  } finally {
    await server?.close();
    await rm(root, { force: true, recursive: true });
  }
});
