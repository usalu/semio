import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import vectors from "./ifc-global-id-index-cases.json";

const app = readFileSync(process.argv[2]!, "utf8");
const { guid, lower, matches, rowCount } = vectors;
const db = new Database(":memory:");
db.exec("CREATE TABLE model (step INTEGER PRIMARY KEY, guid TEXT)");
const insert = db.query("INSERT INTO model VALUES (?1, ?2)");
const find = db.query<{ step: number }, [string]>("SELECT step FROM model WHERE guid = ?1 ORDER BY step");
const entities = new Map(Array.from({ length: rowCount }, (_, index) => {
  const step = index + 1;
  const globalId = matches.includes(step) ? guid : step === 1 ? lower : undefined;
  insert.run(step, globalId ?? null);
  return [String(step), { globalId, fields: new Map(), typeName: "IFCWALL" }] as const;
}));
let entityReads = 0;
const originalGet = entities.get.bind(entities);
entities.get = id => { entityReads++; return originalGet(id); };
const index = new Map<string, string | string[]>();
const collect = app.match(/function retainGlobalId\([\s\S]+?^\}/mu)?.[0];
if (collect) {
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync(collect);
  const retain = new Function(code + ";return retainGlobalId")();
  for (const [id, row] of entities) retain(index, row.globalId, id);
}
const source = app.slice(app.indexOf("async function findEntities()"), app.indexOf("search.oninput ="));
assert.ok(source.startsWith("async function findEntities()"));
const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
const setup = `
let searchGeneration = 0, searchPending = false, matched, entityPage = -1, lastTextSearch;
let search = { value: "" }, searchResult = { textContent: "" };
const locale = "en", labels = { en: { searching: "Searching" } };
function updateControls() {}
function showEntityPage() { shown = [...matched]; }
let shown = [], yields = 0;
const hostContinuations = { yieldContinuation: async () => { yields++; } };
`;
const make = new Function("model", setup + code + ";return async (value) => { search.value = value; await findEntities(); return { shown, yields, entityPage }; }");
const lookup = make({ entities, entityOrder: [...entities.keys()], entitiesByGlobalId: index });
for (const query of [guid, lower, "0" + "z".repeat(21)]) {
  const actual = await lookup(query);
  assert.deepEqual(actual.shown, find.all(query).map(({ step }) => String(step)));
  assert.equal(actual.yields, 0, "Exact GlobalId must publish without scanning continuations");
  assert.equal(entityReads, 0, "Exact GlobalId must use the retained index");
  assert.equal(actual.entityPage, 0);
}
assert.equal(index.get(lower), "1");
assert.deepEqual(index.get(guid), matches.map(String));
db.close();
console.log(JSON.stringify({ records: rowCount, queries: 3, reads: entityReads, matches }));
