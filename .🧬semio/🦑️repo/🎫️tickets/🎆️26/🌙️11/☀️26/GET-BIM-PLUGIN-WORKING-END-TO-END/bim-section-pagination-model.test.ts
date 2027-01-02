import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { buildSectionPaginationIfcV1 } from "./bim-section-pagination-ifc.ts";
import { expectedSectionPaginationIdsV1, exportSectionPaginationIdsV1, requireSectionPaginationCutV1 } from "./bim-section-pagination-model.ts";
import { exactOutlinePagesAcceptanceV1 } from "./bim-outline-exact-pages.ts";
import { JSDOM } from "jsdom";

const fixture = buildSectionPaginationIfcV1();
const expectedKey = (guid: string) => "ifc-" + guid;

function nativeSnapshot() {
  const snapshot = { storeys: { ground: {} }, walls: {}, columns: {},
    wall_types: { standard: { layers: [{ thickness: 0.3 }] } },
    column_types: { square: { profile: { Rectangle: { width: 0.45, depth: 0.45 } } } },
  };
  for (const [index, product] of fixture.products.entries()) {
    const [x, y] = product.centre;
    const common = { name: "Section target " + (index + 1), storey: "ground", base_offset: 0,
      top: { Unconnected: { height: product.height } },
    };
    if (product.kind === "wall") Object.assign(snapshot.walls, { [expectedKey(product.guid)]: {
      ...common, location: "Center", wall_type: "standard",
      axis: { Line: { start: { x: x + product.size[0] / 2, y }, end: { x: x - product.size[0] / 2, y } } },
    } });
    else Object.assign(snapshot.columns, { [expectedKey(product.guid)]: {
      ...common, column_type: "square", position: { x, y }, rotation: 0,
    } });
  }
  return snapshot;
}

test("actual export adapter verifies exact IFC-derived model identities and feeds the mounted paging assertion", async () => {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE product(guid TEXT PRIMARY KEY)");
  const insert = db.query("INSERT INTO product VALUES (?)");
  for (const product of fixture.products) insert.run(product.guid);
  const knownIds = (db.query("SELECT 'ifc-' || guid AS id FROM product ORDER BY guid").all() as { id: string }[]).map(row => row.id);
  const snapshot = nativeSnapshot();
  const exportAdapter = {
    download: async (name: string, action: () => Promise<void>) => {
      expect(name).toBe("section-pagination-native.json");
      await action();
      return Buffer.from(JSON.stringify(snapshot));
    },
    action: async (window: string, name: string, payload: unknown) => {
      expect([window, name, payload]).toEqual(["plan", "exportModel", { format: "json" }]);
    },
  };
  const expected = await exportSectionPaginationIdsV1(exportAdapter as never, fixture.products, fixture.pageSize);
  expect(expected.storey).toBe("ground");
  expect(expected.orderedIds).toEqual(knownIds);
  const { window } = new JSDOM('<div role="listbox" aria-label="Section" tabindex="0"></div>');
  const list = window.document.querySelector<HTMLElement>('[role="listbox"]')!;
  const selectedIds = new Set([knownIds[0]!, knownIds.at(-1)!]);
  let offset = 0;
  try {
    const render = () => {
      list.replaceChildren();
      for (const [index, target] of knownIds.slice(offset, offset + fixture.pageSize).entries()) {
        const row = window.document.createElement("div");
        row.id = "native-" + target;
        row.setAttribute("role", "option");
        row.setAttribute("data-outline-target", target);
        row.setAttribute("aria-posinset", String(offset + index + 1));
        row.setAttribute("aria-setsize", String(knownIds.length));
        row.setAttribute("aria-selected", String(selectedIds.has(target)));
        list.append(row);
      }
      list.setAttribute("aria-activedescendant", list.firstElementChild!.id);
    };
    render();
    list.focus();
    await exactOutlinePagesAcceptanceV1({
      press: async (key: string) => { offset += key === "PageDown" ? fixture.pageSize : -fixture.pageSize; render(); },
      settle: async () => {},
      surface: () => ({ getByRole: () => ({ waitFor: async () => {}, evaluate: (inspect: (element: HTMLElement) => unknown) => inspect(list) }) }),
    } as never, "section", "Section", { ...expected, selectedIds, pageSize: fixture.pageSize });
    expect(offset).toBe(0);
  } finally { window.close(); }
});

test("wrong IFC identity, projected wall/column geometry and population fail the export oracle", () => {
  const firstWall = expectedKey(fixture.products[0]!.guid);
  const firstColumn = expectedKey(fixture.products.find(row => row.kind === "column")!.guid);
  const malformed = [
    (model: any) => { model.walls["ifc-replacement"] = model.walls[firstWall]; delete model.walls[firstWall]; },
    (model: any) => { model.walls[firstWall].axis.Line.start.x += 0.05; },
    (model: any) => { model.columns[firstColumn].position.y += 1; },
    (model: any) => { model.columns[firstColumn].rotation = 1; },
    (model: any) => { model.columns[firstColumn].base_offset = 1; },
    (model: any) => { model.columns[firstColumn].top.Unconnected.height = 2; },
    (model: any) => { delete model.columns[firstColumn]; },
    (model: any) => { model.walls[firstWall].name = "Stale target"; },
  ];
  for (const mutate of malformed) {
    const snapshot = nativeSnapshot();
    mutate(snapshot);
    expect(() => expectedSectionPaginationIdsV1(snapshot, fixture.products, fixture.pageSize)).toThrow(/Native import|Native imported|Missing native/);
  }
  expect(() => expectedSectionPaginationIdsV1(nativeSnapshot(), fixture.products.slice(0, 64), 64)).toThrow("two authored Section pages");
});

test("typed marker proof rejects a different Section, depth, building, or reversed cut", () => {
  const marker = { ...fixture.marker, depth: 1 };
  const views = { original: { kind: "Plan", building: "building" } };
  const storeys = { ground: { building: "building" } };
  const prior = { views, storeys };
  const section = { kind: "Section", building: "building", depth: 1,
    plane: { start: { x: marker.start[0], y: marker.start[1] }, end: { x: marker.end[0], y: marker.end[1] } },
  };
  const after = { views: { ...views, candidate: section }, storeys };
  expect(requireSectionPaginationCutV1(prior, after, marker, "ground")).toBe("candidate");
  expect(() => requireSectionPaginationCutV1(prior, prior, marker, "ground")).toThrow("one native view");
  expect(() => requireSectionPaginationCutV1(after, after, marker, "ground")).toThrow("existing vertical view");
  const elevation = { ...section, kind: "Elevation" };
  expect(() => requireSectionPaginationCutV1(
    { views: { ...views, competing: elevation }, storeys },
    { views: { ...views, competing: elevation, candidate: section }, storeys },
    marker, "ground",
  )).toThrow("existing vertical view");
  expect(() => requireSectionPaginationCutV1(
    prior, { views: { original: elevation, candidate: section }, storeys }, marker, "ground",
  )).toThrow("only vertical view");
  for (const candidate of [
    { ...section, kind: "Elevation" },
    { ...section, depth: 0.1 },
    { ...section, building: "other-building" },
  ]) {
    expect(() => requireSectionPaginationCutV1(prior, { views: { ...views, candidate }, storeys }, marker, "ground"))
      .toThrow("expected Section and depth");
  }
  const reversed = { ...section, plane: { start: section.plane.end, end: section.plane.start } };
  expect(() => requireSectionPaginationCutV1(prior, { views: { ...views, candidate: reversed }, storeys }, marker, "ground"))
    .toThrow("cut or direction");
});
