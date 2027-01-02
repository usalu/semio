import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { buildSectionPaginationIfcV1 } from "./bim-section-pagination-ifc.ts";

test("the checked Section fixture is deterministic with a seventy-product population", () => {
  const fixture = buildSectionPaginationIfcV1();
  expect(fixture).toEqual(buildSectionPaginationIfcV1());
  const local = new URL("./🗑️generated/section-pagination/model.ifc", import.meta.url);
  expect(readFileSync(local, "utf8")).toBe(fixture.ifc);
  expect(Bun.SHA256.hash(fixture.ifc, "hex")).toBe("d861805160fab783580580acf42f0d1c7faaadda490d371293d055255adefd38");
  expect(fixture.products.filter(row => row.kind === "wall")).toHaveLength(66);
  expect(fixture.products.filter(row => row.kind === "column")).toHaveLength(4);
  expect(new Set(fixture.products.map(row => row.guid)).size).toBe(70);
});

test("independent STEP entity and SQLite projection checks locate every authored product across the cut", () => {
  const fixture = buildSectionPaginationIfcV1();
  const lines = [...fixture.ifc.matchAll(/^#(\d+)=(IFC[A-Z0-9]+)\((.+)\);$/gm)];
  const entities = new Map<number, { type: string; args: string }>();
  for (const [, id, type, args] of lines) {
    expect(entities.has(Number(id))).toBe(false);
    entities.set(Number(id), { type, args });
  }
  for (const entity of entities.values()) {
    for (const [, id] of entity.args.matchAll(/#(\d+)/g)) {
      if (!entities.has(Number(id))) throw new Error("Unresolved fixture reference " + id);
    }
  }
  const link = (id: number, type: string) => {
    const entity = entities.get(id);
    if (!entity || entity.type !== type) throw new Error("Expected " + type + " at #" + id);
    return entity.args;
  };
  const links = (args: string) => [...args.matchAll(/#(\d+)/g)].map(([, id]) => Number(id));
  using db = new Database(":memory:");
  db.exec("CREATE TABLE product(guid TEXT PRIMARY KEY, kind TEXT, x REAL, y REAL, width REAL, depth REAL, height REAL)");
  const put = db.query("INSERT INTO product VALUES (?, ?, ?, ?, ?, ?, ?)");
  const contained = [...entities.values()].find(entity => entity.type === "IFCRELCONTAINEDINSPATIALSTRUCTURE")!;
  const members = new Set(links(contained.args).slice(0, -1));
  for (const [id, entity] of entities) {
    if (entity.type !== "IFCWALL" && entity.type !== "IFCCOLUMN") continue;
    if (!members.delete(id)) throw new Error("Product missing storey containment " + id);
    const guid = entity.args.split("'")[1]!;
    const [placement, definition] = links(entity.args);
    const [, axis] = links(link(placement!, "IFCLOCALPLACEMENT"));
    const [point] = links(link(axis!, "IFCAXIS2PLACEMENT3D"));
    const [x, y, z] = link(point!, "IFCCARTESIANPOINT").slice(1, -1).split(",").map(Number);
    const [shape] = links(link(definition!, "IFCPRODUCTDEFINITIONSHAPE"));
    const [, solid] = links(link(shape!, "IFCSHAPEREPRESENTATION"));
    const extrusion = link(solid!, "IFCEXTRUDEDAREASOLID");
    const [profile] = links(extrusion);
    const rectangle = link(profile!, "IFCRECTANGLEPROFILEDEF");
    const [profileAxis] = links(rectangle);
    const [profileCentre] = links(link(profileAxis!, "IFCAXIS2PLACEMENT2D"));
    const [localX, localY] = link(profileCentre!, "IFCCARTESIANPOINT").slice(1, -1).split(",").map(Number);
    const [width, depth] = rectangle.split(",").slice(-2).map(Number);
    const height = Number(extrusion.split(",").at(-1));
    expect(z).toBe(0);
    const wall = entity.type === "IFCWALL";
    if (wall) {
      expect(localX).toBe(width! / 2);
      expect(localY).toBe(0);
    } else {
      expect([localX, localY]).toEqual([0, 0]);
    }
    const normalized = (value: number) => Math.round(value * 1e8) / 1e8;
    put.run(guid, wall ? "wall" : "column", normalized(x! + localX!), normalized(y! + localY!), width!, depth!, height);
  }
  expect(members.size).toBe(0);
  const lexical = [...fixture.products].sort((a,b) => Buffer.compare(Buffer.from(a.guid), Buffer.from(b.guid)));
  expect(db.query("SELECT guid, kind, x, y, width, depth, height FROM product ORDER BY guid").all()).toEqual(
    lexical.map(({ guid, kind, centre: [x, y], size: [width, depth], height }) => ({
      guid, kind, x, y, width, depth, height,
    })),
  );
  const crossing = db.query(`
    SELECT guid FROM product
    WHERE x - width / 2 >= ? AND x + width / 2 <= ?
      AND y - depth / 2 < ? AND y + depth / 2 > ? AND height > 0
    ORDER BY guid
  `).all(fixture.marker.start[0], fixture.marker.end[0], fixture.marker.start[1], fixture.marker.end[1]) as { guid: string }[];
  expect(crossing.map(row => row.guid)).toEqual(lexical.map(row => row.guid));
  expect(crossing.slice(fixture.pageSize)).toHaveLength(6);
});
