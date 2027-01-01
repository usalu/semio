import {expect, test} from "bun:test";
import {SaxesParser} from "saxes";
import {ShapeUtils, Vector2} from "three";
import {energyModel} from "./files.ts";
import fixture from "./gbxml-opening-observation.json" with {type: "json"};
import {openingReceipt, observedDoorPreview, retainsImportedDoor, sameImportedDoor, withConvertedGbxmlDoor, withOmittedGbxmlOpening} from "./gbxml-opening-observation.ts";

test("the browser fixture matches the authored gbXML door and independent area", async () => {
  const path = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const parser = new SaxesParser();
  let opening = false, property = "", kind = "", label = "";
  const coordinates: number[] = [];
  parser.on("opentag", tag => {
    if (tag.name === "Opening" && tag.attributes.id === fixture.openingId) {
      opening = true;
      kind = String(tag.attributes.openingType);
    }
    if (opening) property = tag.name;
  });
  parser.on("text", value => {
    if (opening && property === "Name") label += value;
    if (opening && property === "Coordinate" && value.trim()) coordinates.push(Number(value) * fixture.feetToMetres);
  });
  parser.on("closetag", tag => {
    if (tag.name === "Opening") opening = false;
    property = "";
  });
  parser.write(await Bun.file(path).text()).close();
  expect(label).toBe(fixture.doorName);
  expect(kind).toBe("NonSlidingDoor");
  expect(coordinates).toHaveLength(12);
  for (const [index, value] of fixture.ringM.flat().entries()) expect(coordinates[index]).toBeCloseTo(value, 9);
  const projected = coordinates.filter((_, index) => index % 3 !== 0);
  const polygon = Array.from({length: 4}, (_, index) => new Vector2(projected[index * 2], projected[index * 2 + 1]));
  expect(Math.abs(ShapeUtils.area(polygon))).toBeCloseTo(fixture.doorAreaM2, 9);
});

test("the omission scenario adds one independently parsed opening and retains the authored openings", async () => {
  const path = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const parser = new SaxesParser();
  const openings = new Map<string, string>();
  parser.on("opentag", tag => {
    if (tag.name === "Opening") openings.set(String(tag.attributes.id), String(tag.attributes.openingType));
  });
  const xml = withOmittedGbxmlOpening(await Bun.file(path).text());
  parser.write(xml).close();
  expect([...openings]).toEqual([
    ["op-w", "FixedWindow"], [fixture.omittedOpening.id, fixture.omittedOpening.kind], [fixture.openingId, "NonSlidingDoor"],
  ]);
  expect(xml).toContain(`<Name>${fixture.omittedOpening.name}</Name>`);
});

test("the converted door keeps its declared glazing and the other gbXML openings", async () => {
  const source = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const law = await Bun.file(energyModel("editor", "tests", "natural-file-law", "opening-receipt.json")).json();
  const xml = withOmittedGbxmlOpening(withConvertedGbxmlDoor(await Bun.file(source).text(), law.convertedDoor));
  const parser = new SaxesParser();
  const openings = new Map<string, string[]>();
  const glazing = new Set<string>();
  parser.on("opentag", tag => {
    if (tag.name === "Opening") openings.set(String(tag.attributes.id), [String(tag.attributes.openingType), String(tag.attributes.windowTypeIdRef ?? "")]);
    if (tag.name === "WindowType") glazing.add(String(tag.attributes.id));
  });
  parser.write(xml).close();
  expect(openings.get(law.convertedDoor.id)).toEqual([law.convertedDoor.kind, law.convertedDoor.windowType]);
  expect(glazing.has(law.convertedDoor.windowType)).toBe(true);
  expect(openings.get(fixture.openingId)?.[0]).toBe("NonSlidingDoor");
  expect(openings.get(fixture.omittedOpening.id)?.[0]).toBe(fixture.omittedOpening.kind);
  expect(xml).toContain(`<Name>${law.convertedDoor.name}</Name>`);
});

test("receipt evidence needs a coherent localized warning and omission count", () => {
  const english = "Opened with 12 import warnings, including 2 about openings. Warnings about skipped openings: 1.";
  const german = "Geöffnet mit 12 Importwarnungen, davon 2 zu Öffnungen. Warnungen zu übersprungenen Öffnungen: 1.";
  const en = english + " Glazed doors imported as windows: 1.";
  const de = german + " Verglaste Türen als Fenster importiert: 1.";
  expect(openingReceipt(en, "en", 1, 1)).toBe(true);
  expect(openingReceipt(de, "de", 1, 1)).toBe(true);
  expect(openingReceipt(de, "en")).toBe(false);
  expect(openingReceipt(en.replace("openings: 1.", "openings: 0."), "en", 0, 1)).toBe(true);
  expect(openingReceipt(en, "en", 0)).toBe(false);
  expect(openingReceipt(en, "en", 1, 0)).toBe(false);
  expect(openingReceipt(english, "en", 1, 1)).toBe(false);
  expect(openingReceipt(en.replace("windows: 1", "windows: 2"), "en", 1, 2)).toBe(false);
  expect(openingReceipt(en.replace("openings: 1.", "openings: 3."), "en")).toBe(false);
  expect(openingReceipt(en.replace("12 import", "1 import"), "en")).toBe(false);
  expect(openingReceipt(en.replace("12 import", "999999999999999999999999 import"), "en")).toBe(false);
});

test("scene and saved geometry evidence bind to the same distinguishable door", () => {
  const ring = fixture.ringM;
  const mesh = {id: "energy-door-500000", data: {positions: [ring[0], ring[1], ring[2], ring[0], ring[2], ring[3]].flat()}};
  const item = {id: "d500000", label: fixture.doorName, meshId: mesh.id, objectKind: fixture.doorKind, interactionGranularityId: fixture.doorKind};
  expect(observedDoorPreview([mesh], [item])).toBe("500000");
  expect(observedDoorPreview([mesh], [item], true)).toBeNull();
  expect(observedDoorPreview([mesh], [item], {selectedIds: [item.id]})).toBe("500000");
  expect(observedDoorPreview([mesh], [item], {selectedIds: ["500000"]})).toBeNull();
  expect(observedDoorPreview([mesh], [{...item, interactionGranularityId: "surface"}])).toBeNull();
  expect(observedDoorPreview([mesh], [{...item, id: "500000"}])).toBeNull();
  expect(observedDoorPreview([mesh], [{...item, objectKind: "fenestration"}])).toBeNull();
  expect(observedDoorPreview([mesh], [item, item])).toBeNull();
  expect(observedDoorPreview([{...mesh, data: {positions: mesh.data.positions.slice(0, 9)}}], [item])).toBeNull();
  const model = {doors: [{name: fixture.doorName, id: 500000, area_m2: fixture.doorAreaM2, vertices_m: [...ring].reverse()}]};
  expect(retainsImportedDoor({model}, "500000")).toBe(true);
  expect(retainsImportedDoor({model}, "500001")).toBe(false);
  expect(retainsImportedDoor({model: {doors: [{...model.doors[0], vertices_m: [ring[0], ring[0], ring[2], ring[3]]}]}}, "500000")).toBe(false);
});

test("a native reopen preserves the ordered ring and its host and construction", () => {
  const row = {
    id: 500000, name: fixture.doorName, surface_id: 7, construction_id: 13,
    area_m2: fixture.doorAreaM2, height_m: 2.1336, sill_height_m: 0, vertices_m: fixture.ringM,
  };
  const doc = (door: unknown) => ({model: {doors: [door]}});
  const first = doc(row);
  expect(sameImportedDoor(first, doc(structuredClone(row)), "500000")).toBe(true);
  expect(sameImportedDoor(first, doc({...row, vertices_m: [...row.vertices_m].reverse()}), "500000")).toBe(false);
  expect(sameImportedDoor(first, doc({...row, construction_id: 11}), "500000")).toBe(false);
  expect(sameImportedDoor(first, doc({...row, surface_id: 8}), "500000")).toBe(false);
});
