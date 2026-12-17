import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/";
const edits = [];
async function update(file, replacements) {
  const path = root + file;
  const before = await readFile(path, "utf8");
  let after = before;
  for (const [anchor, replacement] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(anchor).length, 2, `missing or ambiguous anchor in ${file}: ${anchor}`);
    after = after.replace(anchor, replacement);
  }
  edits.push({ path, before, after });
}

await update("🟦️.ts", [
  ["import sql from", 'import type { Process3dRoutePath, Process3dStockMaterial } from "../../../🧬️schema/📸️snapshot/🟦️.ts";\nimport sql from'],
  ['"process3_recipe_wet_cure"]as const;', '"process3_recipe_wet_cure","process3_recipe_routed_pass","process3_measure_routed_pass","process3_routed_point"]as const;'],
  ["const widths=[3,23,4,23,2,11,8,5,3,3,3,3,10,16,6,5,4,4,4,5,19,14,6,4,3,3,8,3,23,7,7,8,5,3,3,5,5];", "const widths=[3,23,5,23,2,11,8,5,3,3,3,3,10,16,6,5,4,4,4,5,19,14,7,4,3,3,8,3,23,7,7,8,5,3,3,5,5,11,5,4,8,9];"],
  ["26:[{index:2,width:64},{index:3,width:64}]};", "26:[{index:2,width:64},{index:3,width:64}],37:[{index:2,width:64},{index:3,width:64},{index:4,width:64}],40:[{index:2,width:64},{index:3,width:64}],41:[{index:3,width:64},{index:4,width:64}]};"],
  ['(step.measure.measure==="drill"?0:2)', '(["cut","attach","routedPass"].includes(step.measure.measure)?2:0)'],
  ['break;default:throw Error("Process3d unknown recipe")', 'break;case"wetCure":await put(38,[id,v.duration,v.width,v.depth]);break;case"routedPass":await put(39,[id,v.diameter,v.depth]);break;default:throw Error("Process3d unknown recipe")'],
  ["s.stockPayload.id,s.stockPayload.label]", "s.stockPayload.id,s.stockPayload.label,s.stockPayload.material??null]"],
  ['break;default:throw Error("Process3d unknown measure")', 'break;case"wetCure":await put(37,[measure,bits(step.measure.durationSeconds),bits(step.measure.blanketWidth),bits(step.measure.blanketDepth)]);break;case"routedPass":{const route=await put(40,[measure,bits(step.measure.diameter),bits(step.measure.depth)]);for(const[n,[x,y]]of step.measure.path.entries())await put(41,[route,BigInt(n),bits(x),bits(y)]);break}default:throw Error("Process3d unknown measure")'],
  ['default:throw Error("Process3d recipe variant differs")', 'case"wetCure":{const r=this.one(38,id)!;return{recipe,duration:t(r,2),width:t(r,3),depth:t(r,4)}}case"routedPass":{const r=this.one(39,id)!;return{recipe,diameter:t(r,2),depth:t(r,3)}}default:throw Error("Process3d recipe variant differs")'],
  ["const stockPayload={id:t(stock,2),label:t(stock,3),", 'const material=optional(stock,4);const stockPayload={id:t(stock,2),label:t(stock,3),...(material===undefined?{}:{material:oneOf<Process3dStockMaterial>(material,["concrete"],"stock material")}),'],
  ['default:throw Error("Process3d measure variant differs")', 'case"wetCure":{const r=rows.one(37,m.rowid)!;measure={measure:"wetCure",durationSeconds:f(r,2,37),blanketWidth:f(r,3,37),blanketDepth:f(r,4,37),pose:p};break}case"routedPass":{const r=rows.one(40,m.rowid)!,points=await rows.list(41,r.rowid);if(points.length!==2)throw Error("Process3d route requires two points");const point=(row:SqliteRow):Process3dRoutePath[number]=>[f(row,3,41),f(row,4,41)];measure={measure:"routedPass",diameter:f(r,2,40),depth:f(r,3,40),path:[point(points[0]!),point(points[1]!)],pose:p};break}default:throw Error("Process3d measure variant differs")'],
]);

const sqlPath = root + "🗄️.sql";
const fromSql = await readFile(sqlPath, "utf8");
const routeTables = fromSql.match(/^CREATE TABLE process3_(?:recipe_routed_pass|measure_routed_pass|routed_point) .*;\n/gm);
const wetCureEnd = fromSql.match(/^CREATE TABLE process3_recipe_wet_cure .*;\n/m);
assert.equal(routeTables?.length, 3);
assert(wetCureEnd);
const toSql = fromSql.includes(wetCureEnd[0] + routeTables.join("")) ? fromSql
  : fromSql.replace(routeTables.join(""), "").replace(wetCureEnd[0], wetCureEnd[0] + routeTables.join(""));
edits.push({ path: sqlPath, before: fromSql, after: toSql });

await update("🧪️tests/🧫️fixtures/🔣️.json", [
  ['    "process3_recipe_disc_cut": 4,', '    "process3_recipe_disc_cut": 6,'],
  ['    "process3_recipe_wet_cure": 5', '    "process3_recipe_wet_cure": 5,\n    "process3_recipe_routed_pass": 4,\n    "process3_measure_routed_pass": 8,\n    "process3_routed_point": 9'],
]);
await update("🧪️tests/🧫️fixtures/🚦️public/🔣️.json", [['"domainTables": 37', '"domainTables": 42']]);
await update("🧪️tests/🚦️public/🟦️.ts", [['"domainTables":37', '"domainTables":42']]);
await update("🧪️tests/🦀️.rs", [
  ["assert_eq!(database.tables.len(), 37)", "assert_eq!(database.tables.len(), 42)"],
  ["'payload','payload')", "'payload','payload',NULL)"],
]);
await update("🧪️tests/🟦️.ts", [
  ["thirty-seven handwritten tables", "handwritten tables"],
  ["complete37table native word", "complete native word"],
  ["expect(database.tables.length).toBe(37)", "expect(database.tables.length).toBe(42)"],
  ["'independent-payload','payload')", "'independent-payload','payload',NULL)"],
  ['import "./🚦️public/🟦️.ts";', `import "./🚦️public/🟦️.ts";
import routeFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/routed-pass.json";

test("Process3d SQLite round-trips exact wet cure, stock material, and ordered route", async () => {
  const expected = full("0000000000000000");
  expected.stockPayload.material = "concrete";
  const word = (value: number) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return { bits: view.getBigUint64(0) };
  };
  const triplet = (values: number[]): [ReturnType<typeof word>, ReturnType<typeof word>, ReturnType<typeof word>] =>
    [word(values[0]!), word(values[1]!), word(values[2]!)];
  const [start, end] = routeFixture.path;
  const point = (values: number[]): [ReturnType<typeof word>, ReturnType<typeof word>] =>
    [word(values[0]!), word(values[1]!)];
  const capabilities = expected.workshop.machines[0]!.capabilities;
  capabilities[0]!.recipe = { recipe: "wetCure", duration: "duration", width: "width", depth: "depth" };
  capabilities[1]!.recipe = { recipe: "routedPass", diameter: "cutter", depth: "depth" };
  expected.stepPayloads.push(
    { id: "cure", input: expected.stockId, label: "Cure", enabled: true, origin: undefined,
      measure: { measure: "wetCure", pose: expected.stockPayload.pose, durationSeconds: word(3600), blanketWidth: word(0.6), blanketDepth: word(0.4) } },
    { id: "route", input: expected.stockId, label: "Route", enabled: true, origin: undefined,
      measure: { measure: "routedPass", pose: { position: triplet(routeFixture.pose.position), axis: triplet(routeFixture.pose.axis), angle: word(routeFixture.pose.angle) },
        diameter: word(routeFixture.diameter), depth: word(routeFixture.depth), path: [point(start!), point(end!)] } },
  );
  const database = await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected, { maxRows: 339 });
  expect(database.tables.flatMap(table => table.rows).length).toBe(339);
  expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
  const sqlite = Database.deserialize(await exportSqliteDatabase(database), { safeIntegers: true });
  try {
    expect(sqlite.query("SELECT material FROM process3_stock_payload").get()).toEqual({ material: "concrete" });
    expect(sqlite.query("SELECT duration_seconds_ieee754_bits FROM process3_measure_wet_cure").get())
      .toEqual({ duration_seconds_ieee754_bits: word(3600).bits });
    expect(sqlite.query("SELECT ordinal, x_ieee754_bits, y_ieee754_bits FROM process3_routed_point ORDER BY ordinal").all())
      .toEqual(routeFixture.path.map(([x, y], ordinal) =>
        ({ ordinal: BigInt(ordinal), x_ieee754_bits: BigInt.asIntN(64, word(x!).bits), y_ieee754_bits: BigInt.asIntN(64, word(y!).bits) })));
    expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);
    sqlite.run("DELETE FROM process3_routed_point WHERE ordinal = 1");
    const malformed = await importSqliteDatabase(sqlite.serialize());
    await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(malformed)).rejects.toThrow("two points");
  } finally { sqlite.close(); }
});`],
]);

if (Bun.argv.includes("--apply")) {
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`Verified ${edits.length} TypeScript, SQL, and fixture updates`);
