import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const root = new URL("../../../../../../../", import.meta.url);
const load = (path: string) => import(new URL(path, root).href);

test("maximum Terrain picker chunks fit actual Pack and shard ingress", async () => {
  const { importPayloadChunks, importChunkArguments, importChunkWithIntegerCarriers } = await load("🧰️framework/🔨️modules/🎠️kernel/🗄️file-open-import/🟦️.ts");
  const { encodePackValue, decodePackValue, packUInt } = await load("🧰️framework/🔨️modules/🎁️packs/🟦️.ts");
  const { createShardCommandIngressPages } = await load("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts");
  const { maximumTerrainBrowserRaster } = await load(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END/terrain-browser-fixtures.mjs");
  const { selected } = await maximumTerrainBrowserRaster(), payload = selected.toString("utf8"), chunks = importPayloadChunks(payload), db = new Database(":memory:");
  try {
    expect(chunks.length).toBe(2);
    const observed: string[] = [];
    for (const chunk of chunks) {
      const args = importChunkWithIntegerCarriers(importChunkArguments("signed-maximum.asc", chunk), packUInt);
      const invocation = { address: { owner: { app: { pluginId: "gis", appId: "s.gis.gisterrain@1/*#editor" } }, commandId: "importElevationGridFile" }, arguments: args };
      const wire = encodePackValue(invocation), pages = createShardCommandIngressPages({ owner: 1n, generation: 1n, commandIndex: 0, commandCount: 1, instance: 1, seq: 1n, command: wire });
      const joined = Buffer.concat(pages.map((page: { bytes: Uint8Array }) => Buffer.from(page.bytes))), decoded = decodePackValue(joined) as any;
      expect(joined.equals(Buffer.from(wire))).toBe(true);
      expect(wire.length).toBeLessThan(65536);
      expect(decoded.arguments.chunk).toEqual({ kind: "uint", value: BigInt(chunk.chunk) });
      expect(decoded.arguments.chunkCount).toEqual({ kind: "uint", value: 2n });
      observed.push(decoded.arguments.payload);
    }
    expect(observed.join("")).toBe(payload);
    expect(db.query<{ size: number }, [string]>("select length(cast(? as blob)) size").get(observed.join(""))!.size).toBe(65536);
  } finally { db.close(); }
});
