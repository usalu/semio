import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";

const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const read = (file: string) => JSON.parse(readFileSync(root + "/" + file, "utf8"));
const fixtures = [
  ["surface", "🧱️surface/🪚️delete/🧪️native/🧫️fixtures/doors.json", "surface_id"],
  ["construction", "🏗️construction/🧨️delete/🧪️native/🧫️fixtures/doors.json", "construction_id"],
] as const;

test.each(fixtures)("a door retains its referenced %s through deletion", (_kind, file, field) => {
  const fixture = read(file);
  const validate = new Ajv().compile({
    type: "object", required: ["model", "cases", "cancelAt"],
    properties: {
      model: {type: "object", required: ["doors"], properties: {doors: {type: "array", minItems: 1, items: {
        type: "object", required: ["id", "surface_id", "construction_id"],
        properties: {id: {type: "integer"}, surface_id: {type: "integer"}, construction_id: {type: "integer"}},
      }}}},
      cases: {type: "array", minItems: 2},
      cancelAt: {type: "array", minItems: 1, items: {type: "integer", minimum: 0}},
    },
  });
  expect(validate(fixture)).toBe(true);
  const db = new Database(":memory:");
  db.run("CREATE TABLE door (id INTEGER PRIMARY KEY, surface_id INTEGER NOT NULL, construction_id INTEGER NOT NULL)");
  for (const door of fixture.model.doors) db.run("INSERT INTO door VALUES (?, ?, ?)", [door.id, door.surface_id, door.construction_id]);
  for (const item of fixture.cases) {
    const found = db.query(`SELECT count(*) AS n FROM door WHERE ${field} = ?`).get(item.payload.id) as {n: number};
    expect(found.n > 0).toBe(item.outcome === "referenced");
  }
  db.close();
});

test("construction reference recipe admits the real door row", () => {
  const schema = read("🏗️construction/🧨️delete/🧬️schema/🔣️.json");
  expect(schema["x-semio-energy-operation"].restriction.sources).toContainEqual({
    kind: "references", row: "StateDoor", branch: "geometry", collection: "doors", field: "construction_id", storage: "direct",
  });
});

test("door deletion recreates the exact row and its former rank", () => {
  const fixture = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/doors.json");
  const create = new Ajv({strict: false}).compile(read("🚪️door/🛎️create/🧬️schema/🔣️.json"));
  const db = new Database(":memory:");
  db.run("CREATE TABLE door (rank INTEGER PRIMARY KEY, payload TEXT NOT NULL)");
  for (const [rank, row] of fixture.existingRows.entries()) db.run("INSERT INTO door VALUES (?, ?)", [rank, JSON.stringify(row)]);
  const rows = db.query("SELECT payload FROM door ORDER BY rank").all() as {payload: string}[];
  for (const item of fixture.cases.filter((entry: any) => entry.outcome === "changed")) {
    const source = fixture.existingRows.find((row: any) => row.id === item.payload.id);
    const inverse = item.inverseSteps[0].Create;
    expect(create({mutation: "createDoor", ...inverse})).toBe(true);
    expect(JSON.parse(rows[inverse.index]!.payload)).toEqual(source);
    expect(inverse.verticesM).toEqual(source.vertices_m);
    expect(inverse.constructionId).toBe(source.construction_id);
    expect(inverse.surfaceId).toBe(source.surface_id);
  }
  db.close();
});

test("door ring creation follows the schema and independent SQLite point census", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const create = new Ajv({strict: false, strictNumbers: true}).compile(read("🚪️door/🛎️create/🧬️schema/🔣️.json"));
  const db = new Database(":memory:");
  for (const row of law.cases.slice(0, 4)) {
    const payload = {mutation: "createDoor", ...row.payload};
    const count = (db.query("SELECT json_array_length(?) AS n").get(JSON.stringify(payload.verticesM)) as {n: number}).n;
    const valid = count === 0 || count >= 3;
    expect(create(payload)).toBe(valid);
    expect(row.outcome === "changed").toBe(valid);
  }
  const malformed = structuredClone(law.cases[3].payload);
  malformed.verticesM[1][0] = Number.NaN;
  expect(create({mutation: "createDoor", ...malformed})).toBe(false);
  malformed.verticesM[1][0] = Infinity;
  expect(create({mutation: "createDoor", ...malformed})).toBe(false);
  db.close();
});

test("door creation IDs cannot collide with an existing surface or window", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const schema = read("🚪️door/🛎️create/🧬️schema/🔣️.json");
  expect(schema["x-semio-energy-operation"].rules).toContainEqual({
    input: "id", kind: "absent-reference", storage: "direct", collections: ["Surfaces", "Fenestrations"], target: "row",
  });
  const db = new Database(":memory:");
  db.run("CREATE TABLE identity (id INTEGER NOT NULL, family TEXT NOT NULL)");
  for (const [family, rows] of [["surface", law.model.surfaces], ["window", law.model.fenestrations], ["door", law.existingRows]] as const) {
    for (const row of rows as {id: number}[]) db.run("INSERT INTO identity VALUES (?, ?)", [row.id, family]);
  }
  for (const row of law.cases.filter((entry: any) => entry.outcome === "duplicate")) {
    const found = db.query("SELECT count(*) AS n FROM identity WHERE id = ?").get(row.payload.id) as {n: number};
    expect(found.n).toBeGreaterThan(0);
  }
  expect((db.query("SELECT count(*) AS n FROM identity WHERE id = 30").get() as {n: number}).n).toBe(0);
  db.close();
});

test("the native recipe schema requires the actual typed door identity sources", () => {
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  const validate = new (require("ajv/dist/2020").default)({strict: true}).compile(read("✨️derive/🧬️schema/🔣️.json"));
  expect(validate(operation)).toBe(true);
  for (const field of ["storage", "collections", "target"]) {
    const invalid = structuredClone(operation);
    delete invalid.rules[0][field];
    expect(validate(invalid)).toBe(false);
  }
  const invalid = structuredClone(operation);
  invalid.rules[0].collections = ["DoorInvented"];
  expect(validate(invalid)).toBe(false);
});

test("door construction layer sequences match the independent SQLite material census", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input: "construction_id", kind: "door-construction"});
  const db = new Database(":memory:");
  db.run("CREATE TABLE material (id INTEGER NOT NULL, family TEXT NOT NULL)");
  for (const [family, rows] of [["opaque", law.model.materials], ["pane", law.model.glazing_materials], ["gas", law.model.gas_materials]] as const) {
    for (const row of rows as {id: number}[]) db.run("INSERT INTO material VALUES (?, ?)", [row.id, family]);
  }
  for (const row of law.cases.filter((entry: any) => entry.payload.constructionId !== 3)) {
    const construction = law.model.constructions.find((item: any) => item.id === row.payload.constructionId);
    const layers: number[] = construction.layer_material_ids;
    const classified = layers.map(id => new Set((db.query("SELECT family FROM material WHERE id = ?").all(id) as {family: string}[]).map(item => item.family)));
    const glazing = classified.some(families => families.has("pane") || families.has("gas"));
    const valid = glazing
      ? layers.length % 2 === 1 && layers.length < 8 && classified.every((families, index) => families.has(index % 2 ? "gas" : "pane"))
      : layers.length > 0 && classified.every(families => families.has("opaque"));
    expect(row.outcome === "changed").toBe(valid);
  }
  db.close();
});

test("authored door geometry vectors agree with an independent SQLite triangle and plane test", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input: "vertices_m", kind: "door-polygon", partner: "surface_id"});
  const db = new Database(":memory:");
  for (const row of law.cases.slice(14, 17)) {
    const points = JSON.stringify(row.payload.verticesM);
    const result = db.query(`WITH points AS (SELECT json_extract(value, '$[0]') x, json_extract(value, '$[1]') y, json_extract(value, '$[2]') z FROM json_each(?)), cross_area AS (
      SELECT abs((json_extract(?,'$[1][0]')-json_extract(?,'$[0][0]'))*(json_extract(?,'$[2][2]')-json_extract(?,'$[0][2]'))-(json_extract(?,'$[2][0]')-json_extract(?,'$[0][0]'))*(json_extract(?,'$[1][2]')-json_extract(?,'$[0][2]'))) area)
      SELECT (SELECT count(*) FROM points WHERE abs(y)>0.001 OR x<0 OR x>4 OR z<0 OR z>4) AS outside, area FROM cross_area`).get(points, points, points, points, points, points, points, points, points) as {outside: number; area: number};
    expect(result.outside === 0 && result.area >= 2e-9).toBe(row.outcome === "changed");
  }
  db.close();
});

test("door ring self-intersection is refused by the independent SQLite edge oracle", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const row = law.cases[17];
  const [a,b,c,d] = row.payload.verticesM.map(([x, _y, z]: number[]) => ({x,z}));
  const db = new Database(":memory:");
  const orient = db.query("SELECT (?1-?3)*(?6-?4)-(?2-?4)*(?5-?3) AS v");
  const side = (p: any, q: any, r: any) => (orient.get(q.x,q.z,p.x,p.z,r.x,r.z) as {v:number}).v;
  expect(side(a,b,c)*side(a,b,d)).toBeLessThan(0);
  expect(side(c,d,a)*side(c,d,b)).toBeLessThan(0);
  expect(row.outcome).toBe("invalid");
  db.close();
});

test("interzone door ownership agrees with the independent SQLite opening census", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input:"surface_id",kind:"door-interzone"});
  const db = new Database(":memory:");
  db.run("CREATE TABLE opening(surface_id INTEGER NOT NULL)");
  for (const row of [...law.existingRows, ...law.model.fenestrations]) db.run("INSERT INTO opening VALUES (?)", [row.surface_id]);
  for (const row of law.cases.slice(18, 20)) {
    const host = law.model.surfaces.find((surface: any) => surface.id === row.payload.surfaceId);
    const partner = host.outside_boundary_condition.Interzone;
    const count = (db.query("SELECT COUNT(*) AS n FROM opening WHERE surface_id = ?").get(partner) as {n:number}).n;
    expect(row.outcome === "changed").toBe(count === 0);
  }
  db.close();
});

test("door area admission agrees with the independent SQLite opening census", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input:"surface_id",kind:"door-opening-area"});
  const db = new Database(":memory:");
  db.run("CREATE TABLE opening(surface_id INTEGER NOT NULL, area REAL NOT NULL)");
  for (const row of [...law.existingRows, ...law.model.fenestrations]) db.run("INSERT INTO opening VALUES (?, ?)", [row.surface_id,row.area_m2]);
  for (const row of law.cases.slice(20, 22)) {
    const total = (db.query("SELECT coalesce(sum(area),0) + ? AS area FROM opening WHERE surface_id = ?").get(row.payload.areaM2,row.payload.surfaceId) as {area:number}).area;
    expect(row.outcome === "changed").toBe(total <= 16.0 + 1e-6);
  }
  db.close();
});

test("authored opening overlap agrees with independent SQLite rectangle intersections", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input:"vertices_m",kind:"door-authored-overlap",partner:"surface_id"});
  const db = new Database(":memory:");
  for (const row of law.cases.slice(22,24)) {
    const ring = row.payload.verticesM;
    const minX = Math.min(...ring.map((p: number[]) => p[0])), maxX = Math.max(...ring.map((p: number[]) => p[0]));
    const minZ = Math.min(...ring.map((p: number[]) => p[2])), maxZ = Math.max(...ring.map((p: number[]) => p[2]));
    const overlap = (db.query("SELECT (?1 < 2 AND ?2 > 1 AND ?3 < 0.8 AND ?4 > 0) AS yes").get(minX,maxX,minZ,maxZ) as {yes:number}).yes;
    expect(row.outcome === "invalid").toBe(Boolean(overlap));
  }
  db.close();
});

test("equal aperture bay centers match the independent SQLite window census", () => {
  const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/aperture-bays.json","utf8"));
  const db = new Database(":memory:");
  db.run("CREATE TABLE opening(rank INTEGER, host INTEGER, authored REAL, expected REAL)");
  for (const [rank,row] of fixture.windows.entries()) db.run("INSERT INTO opening VALUES (?,?,?,?)",[rank,row.host,row.authoredCenter,row.center]);
  const rows = db.query(`SELECT expected, coalesce(authored, (?1 * (row_number() OVER (PARTITION BY host ORDER BY rank) - 0.5) / count(*) OVER (PARTITION BY host))) AS actual FROM opening ORDER BY rank`).all(fixture.hostWidth) as {expected:number,actual:number}[];
  for (const row of rows) expect(row.actual).toBe(row.expected);
  db.close();
});

test("implicit door bay uses the post-insertion window and door census", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const operation = read("🚪️door/🛎️create/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  expect(operation.rules).toContainEqual({input:"surface_id",kind:"door-implicit-placement"});
  const db = new Database(":memory:");
  db.run("CREATE TABLE opening(surface_id INTEGER NOT NULL, family TEXT NOT NULL)");
  for (const [family, rows] of [["window",law.model.fenestrations],["door",law.existingRows]] as const) for (const row of rows as {surface_id:number}[]) db.run("INSERT INTO opening VALUES (?,?)",[row.surface_id,family]);
  const census = db.query("SELECT COUNT(*) AS n, sum(family='window') AS windows FROM opening WHERE surface_id=10").get() as {n:number,windows:number};
  expect(census.n).toBe(3);
  expect(census.windows).toBe(1);
  const position = census.n, count = census.n + 1, center = 4 * (position + 0.5) / count;
  expect(center).toBe(3.5);
  for (const row of law.cases.slice(24,26)) expect(row.payload.sillHeightM + row.payload.heightM > 4).toBe(true);
  db.close();
});

test("post-insertion implicit bays are compared with authored openings", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const db = new Database(":memory:");
  const overlap = db.query("SELECT (?1 < ?2 AND ?3 > ?4 AND ?5 < ?6 AND ?7 > ?8) AS yes");
  expect((overlap.get(2.75,3.7,3.25,3,0,1.5,2,0) as {yes:number}).yes).toBe(1);
  expect((overlap.get(0.85,1.1,1.15,0.9,0.5,1.2,1.5,0.6) as {yes:number}).yes).toBe(1);
  expect(law.cases[26].outcome).toBe("invalid");
  expect(law.cases[27].outcome).toBe("invalid");
  db.close();
});

test("deleting a door refuses a newly overlapping implicit sibling bay", () => {
  const law = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/bays.json");
  const db = new Database(":memory:");
  const row = db.query("SELECT (?1 < ?2 AND ?3 > ?4 AND ?5 < ?6 AND ?7 > ?8) AS yes").get(2.75,3.2,3.25,2.8,0,1.5,2,0.5) as {yes:number};
  expect(row.yes).toBe(1);
  expect(law.cases[1].outcome).toBe("referenced");
  db.close();
});

test("door deletion schema binds its post-removal bay restriction", () => {
  const operation = read("🚪️door/🗝️delete/🧬️schema/🔣️.json")["x-semio-energy-operation"];
  const validate = new (require("ajv/dist/2020").default)({strict:true}).compile(read("✨️derive/🧬️schema/🔣️.json"));
  expect(operation.restriction).toEqual({kind:"door-bay"});
  expect(validate(operation)).toBe(true);
  const invalid = structuredClone(operation);
  invalid.restriction.extra = "unknown";
  expect(validate(invalid)).toBe(false);
});

test("an invalid original bay is refused even when the new census would move it clear", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const db = new Database(":memory:");
  const overlap = db.query("SELECT (?1 < ?2 AND ?3 > ?4) AS yes");
  expect((overlap.get(0.85,1.1,1.15,0.9) as {yes:number}).yes).toBe(1);
  expect((overlap.get(2/3-0.15,1.1,2/3+0.15,0.9) as {yes:number}).yes).toBe(0);
  expect(law.cases[28].outcome).toBe("invalid");
  const deletion = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/original-bays.json");
  expect(deletion.cases[0].outcome).toBe("referenced");
  db.close();
});

test("explicit global door ranks determine the post-insertion host bay", () => {
  const law = read("🚪️door/🛎️create/🧪️native/🧫️fixtures/rings.json");
  const db = new Database(":memory:");
  db.run("CREATE TABLE door(rank INTEGER,id INTEGER,surface_id INTEGER)");
  for (const [rank,row] of law.existingRows.entries()) db.run("INSERT INTO door VALUES (?,?,?)",[rank,row.id,row.surface_id]);
  for (const row of law.cases.slice(29,31)) {
    const before = (db.query("SELECT COUNT(*) AS n FROM door WHERE rank < ? AND surface_id = ?").get(row.payload.index,row.payload.surfaceId) as {n:number}).n;
    const windows = (db.query("SELECT COUNT(*) AS n FROM json_each(?) WHERE json_extract(value,'$.surface_id') = ?").get(JSON.stringify(law.model.fenestrations),row.payload.surfaceId) as {n:number}).n;
    expect(windows + before).toBe(1 + row.payload.index);
    expect(row.after.indexOf(row.payload.id)).toBe(row.payload.index);
  }
  db.close();
});

test("deletion inverse eligibility vectors identify missing construction and blank name", () => {
  const name = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/invalid-name.json");
  const construction = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/invalid-construction.json");
  const db = new Database(":memory:");
  expect((db.query("SELECT length(trim(?)) AS n").get(name.existingRows[0].name) as {n:number}).n).toBe(0);
  expect(construction.model.constructions.some((row: any) => row.id === construction.existingRows[0].construction_id)).toBe(false);
  expect(name.cases[0].outcome).toBe("referenced");
  expect(construction.cases[0].outcome).toBe("referenced");
  db.close();
});

test("restoration vectors cover identity, area, polygon, overlap and interzone violations", () => {
  for (const kind of ["identity","area","polygon","overlap","interzone"]) {
    const law = read(`🚪️door/🗝️delete/🧪️native/🧫️fixtures/invalid-${kind}.json`);
    expect(law.cases[0].outcome).toBe("referenced");
  }
  const law = read("🚪️door/🗝️delete/🧪️native/🧫️fixtures/invalid-identity.json");
  const db = new Database(":memory:");
  db.run("CREATE TABLE surface(id INTEGER)");
  for (const row of law.model.surfaces) db.run("INSERT INTO surface VALUES (?)",[row.id]);
  expect((db.query("SELECT COUNT(*) AS n FROM surface WHERE id = ?").get(law.existingRows[0].id) as {n:number}).n).toBe(1);
  db.close();
});
