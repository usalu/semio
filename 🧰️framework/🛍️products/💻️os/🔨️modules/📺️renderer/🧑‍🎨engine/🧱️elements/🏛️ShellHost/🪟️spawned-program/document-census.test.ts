import { expect, test } from "bun:test";
import { committedDocumentIdV1, commitDocumentCensusV1, documentCensusRevisionV1, notifyDocumentCensusV1, subscribeDocumentCensusV1 } from "./📇️document-census.ts";

test("census publishes only a committed exact owner and refreshes on replacement and close", () => {
  const map = new Map<string, { documentId: string; session: { pluginId: string; app: { id: string }; instanceId: number } }>();
  const mapOwner = { documentId: "map-document", session: { pluginId: "gis", app: { id: "map" }, instanceId: 1 } };
  const terrain = { documentId: "terrain-document", session: { pluginId: "gis", app: { id: "terrain" }, instanceId: 2 } };
  const events: number[] = [];
  const unsubscribe = subscribeDocumentCensusV1(map, () => events.push(documentCensusRevisionV1(map)));
  map.set("map", mapOwner);
  notifyDocumentCensusV1(map);
  expect(committedDocumentIdV1(map, "gis", "map", 1)).toBeUndefined();
  commitDocumentCensusV1(map, mapOwner);
  map.set("terrain", terrain);
  commitDocumentCensusV1(map, terrain);
  expect(committedDocumentIdV1(map, "gis", "map", 1)).toBe("map-document");
  expect(committedDocumentIdV1(map, "gis", "terrain", 2)).toBe("terrain-document");
  const replacement = { ...mapOwner, documentId: "map-replaced" };
  map.set("map", replacement);
  notifyDocumentCensusV1(map);
  expect(committedDocumentIdV1(map, "gis", "map", 1)).toBeUndefined();
  commitDocumentCensusV1(map, replacement);
  expect(committedDocumentIdV1(map, "gis", "map", 1)).toBe("map-replaced");
  map.delete("map");
  notifyDocumentCensusV1(map);
  expect(committedDocumentIdV1(map, "gis", "map", 1)).toBeUndefined();
  expect(events).toEqual([1, 2, 3, 4, 5, 6]);
  unsubscribe();
});
