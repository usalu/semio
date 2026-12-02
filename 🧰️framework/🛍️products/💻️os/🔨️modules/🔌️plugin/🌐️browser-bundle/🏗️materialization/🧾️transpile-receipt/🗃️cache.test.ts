import { expect, test } from "bun:test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { stageCacheV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { verifiedStageV1 } from "../🚀️commands/🟦️.ts";

test("verified observations retain restored cache results on misses, hits and competing publishers", async () => {
  const root = await mkdtemp(join(tmpdir(), "receipt-stage-"));
  try {
    const cache = stageCacheV1(join(root, "cache")), key = fixture.transpile.key, signal = new AbortController().signal;
    let produced = 0;
    const produce = async (directory: string) => { produced++; await writeFile(join(directory, "example.core.wasm"), "core"); await writeFile(join(directory, "example.js"), "js"); };
    const first = join(root, "first"), miss = await cache.run(key, first, produce, signal);
    expect(await verifiedStageV1(key, miss, first, signal)).toEqual(fixture.transpile);
    const second = join(root, "second"), hit = await cache.run(key, second, produce, signal);
    expect(hit.hit).toBe(true); expect(produced).toBe(1);
    expect(await verifiedStageV1(key, hit, second, signal)).toEqual(fixture.transpile);
    await writeFile(join(second, "example.core.wasm"), "evil");
    await expect(verifiedStageV1(key, hit, second, signal)).rejects.toThrow();
    const race = stageCacheV1(join(root, "race"));
    const outputs = [join(root, "a"), join(root, "b")];
    const results = await Promise.all(outputs.map(output => race.run(key, output, produce, signal)));
    for (let i = 0; i < outputs.length; i++) expect(await verifiedStageV1(key, results[i]!, outputs[i]!, signal)).toEqual(fixture.transpile);
    const cancelled = new AbortController(); cancelled.abort();
    await expect(verifiedStageV1(key, hit, first, cancelled.signal)).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});
