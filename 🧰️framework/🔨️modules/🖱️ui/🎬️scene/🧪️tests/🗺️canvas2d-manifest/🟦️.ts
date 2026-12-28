import { expect, test } from "bun:test";

import fixture from "../🧫️fixtures/🗺️canvas2d-manifest/🔣️.json";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords, canvas2dManifestEntries, canvas2dManifestPicture, type Canvas2dLayerRecord } from "../../🛤️lanes/🟦️.ts";

const record = (index: number, value: number): Canvas2dLayerRecord => ({ id: `layer-${index}`, value, transform: [1, 0, 0, 1, index, 0] });

function pictured(layers: number) {
  const bodies = new Map<string, readonly Canvas2dLayerRecord[]>();
  const entries = Array.from({ length: Math.ceil(layers / fixture.recordsPerChunk) }, (_, chunk) => {
    const first = chunk * fixture.recordsPerChunk;
    const records = Array.from({ length: Math.min(fixture.recordsPerChunk, layers - first) }, (_, at) => record(first + at, 0));
    bodies.set(`r${chunk}.0`, records);
    return { id: `chunk:${chunk}`, content: `r${chunk}.0`, records: records.length };
  });
  return { entries, bodies };
}

for (const layers of fixture.layers) {
  test(`a manifest of ${layers} layers paints what arrived, keeps stale chunks and never needs the whole text`, () => {
    const { entries, bodies } = pictured(layers);
    const lane = JSON.stringify(entries);
    expect(canvas2dManifestEntries(lane)).toEqual(entries);
    expect(canvas2dManifestEntries(JSON.stringify([record(0, 0)]))).toBeUndefined();
    const held = new Map<string, readonly Canvas2dLayerRecord[]>();
    const arrived = new Map<string, unknown>();
    const show = () => canvas2dManifestPicture(entries, arrived, held);
    expect(show().missing).toBe(entries.length);
    const order = entries.map((_, at) => at).sort((left, right) => (left * fixture.stride) % entries.length - (right * fixture.stride) % entries.length);
    let shown = 0;
    for (let at = 0; at < order.length; at += fixture.perBatch) {
      for (const chunk of order.slice(at, at + fixture.perBatch)) arrived.set(entries[chunk]!.content, bodies.get(entries[chunk]!.content));
      const picture = show();
      const count = canvas2dLayerRecords(picture.layersJson).length;
      expect(count).toBeGreaterThan(shown);
      expect(picture.layersJson.length).toBeLessThan(64);
      expect(picture.missing).toBe(entries.length - Math.min(entries.length, at + fixture.perBatch));
      shown = count;
    }
    expect(shown).toBe(layers);
    const complete = show();
    expect(show().layersJson).toBe(complete.layersJson);

    const changed = { ...entries[1]!, content: "r1.1" };
    entries[1] = changed;
    const loading = show();
    expect(loading.missing).toBe(1);
    expect(canvas2dLayerRecords(loading.layersJson).length).toBe(layers);
    arrived.set(changed.content, bodies.get("r1.0")!.map((row) => ({ ...row, value: 1 })));
    const after = canvas2dLayerRecords(show().layersJson);
    expect(after.length).toBe(layers);
    expect(after[fixture.recordsPerChunk]!["value"]).toBe(1);
    expect(after[0]).toBe(canvas2dLayerRecords(complete.layersJson)[0]!);

    arrived.delete(entries[0]!.content);
    const evicted = show();
    expect(evicted.missing).toBe(1);
    expect(canvas2dLayerRecords(evicted.layersJson).length).toBe(layers);

    const overlay = JSON.stringify([{ id: "meta:moved", role: "move", ids: ["layer-0", "layer-2"], matrix: [1, 0, 0, 1, 5, 7] }, { ...record(3, 9), replaces: true }]);
    const folded = canvas2dLayerRecords(canvas2dFoldedLayersJson(evicted.layersJson, overlay));
    expect(folded.length).toBe(layers);
    expect(folded[0]!["transform"]).toEqual([1, 0, 0, 1, 5, 7]);
    expect(folded[1]!["transform"]).toEqual([1, 0, 0, 1, 1, 0]);
    expect(folded[2]!["transform"]).toEqual([1, 0, 0, 1, 7, 7]);
    expect(folded[3]!["value"]).toBe(9);
  });
}

test("the selection chunk is read after the meta record", () => {
  const entries = [{ id: "chunk:selection", content: "s.1", records: 1 }, { id: "chunk:0", content: "r.1", records: 1 }];
  const contents = new Map<string, unknown>([["s.1", [{ id: "meta:selection", role: "meta", selectionIds: ["a"] }]], ["r.1", [record(0, 0)]]]);
  const picture = canvas2dManifestPicture(entries, contents, new Map());
  const folded = canvas2dLayerRecords(canvas2dFoldedLayersJson(picture.layersJson, JSON.stringify([{ id: "meta:utility", role: "meta", utility: "select" }])));
  expect(folded.map((row) => row.id)).toEqual(["layer-0", "meta:utility", "meta:selection"]);
});
