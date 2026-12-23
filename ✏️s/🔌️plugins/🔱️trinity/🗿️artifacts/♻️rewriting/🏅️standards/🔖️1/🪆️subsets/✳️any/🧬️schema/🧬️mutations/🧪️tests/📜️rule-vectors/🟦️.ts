/** 📜️ Every hand-authored rule vector agrees with the JSON Schemas (Ajv), the TypeScript diff and inverse, and SQLite under `🗄️.sql`.
 * @see ../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔀️commuting/🔣️.json */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {semioSchemaAjvV1} from "@semio-tech/framework/schema/oracles/validator";
import {frameworkSourceUrl} from "@semio-tech/framework/test/source-text";
import {exportSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
import * as owner from "../../../../../../../../🟦️.ts";

const ANY = new URL("../../../../", import.meta.url);
const FIXTURES = new URL("🧪️tests/🧫️fixtures/🧬️mutations/", ANY);
const LEAVES = new URL("🧬️schema/🧬️mutations/", ANY);
const read = (path: string, root: URL = ANY) => JSON.parse(readFileSync(new URL(path, root), "utf8"));
const folders = (root: URL) => readdirSync(root, {withFileTypes: true}).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
const vectors = folders(FIXTURES).flatMap((leaf) => folders(new URL(`${leaf}/`, FIXTURES)).map((name) => `${leaf}/${name}/`));

const specification = new URL("🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/", ANY);
const ajv = semioSchemaAjvV1({allErrors: true});
for (const url of read("🧫️fixtures/🌳️typed/🔣️.json", specification).schemaDocuments) ajv.addSchema(read(url, specification));
const artifactSchema = read("🧬️schema/🔣️.json");
ajv.addSchema(artifactSchema);
ajv.addSchema(JSON.parse(readFileSync(frameworkSourceUrl("🔨️modules/📡️replication/🎮️mutation/🗂️map/🧬️schema/🔣️.json"), "utf8")));
for (const leaf of folders(LEAVES)) if (existsSync(new URL(`${leaf}/🧬️schema/🔣️.json`, LEAVES))) ajv.addSchema(read(`${leaf}/🧬️schema/🔣️.json`, LEAVES));
const validSnapshot = ajv.getSchema(artifactSchema.$id)!;
const validMutation = ajv.compile(read("🧬️schema/🧬️mutations/🔣️.json"));
const validDiff = ajv.compile(read("🧬️schema/🔺️diff/🔣️.json"));

const replay = (snapshot: owner.RewritingArtifact, mutation: owner.RewriteRuleMutation) => {
  const outcome = owner.mutationOutcome(mutation, snapshot);
  return {outcome, next: owner.applyRewritingDiff(snapshot, outcome.diff)};
};
const restore = (after: owner.RewritingArtifact, inverse: owner.RewriteRuleMutation[]) => [...inverse].reverse().reduce((state, mutation) => {
  const {outcome, next} = replay(state, mutation);
  expect(outcome.status).toBe("applied");
  return next;
}, after);

async function relational(snapshot: owner.RewritingArtifact): Promise<Database> {
  const projected = Database.deserialize(await exportSqliteDatabase(await owner.rewritingSnapshotToSqliteDatabase(snapshot)));
  const declared = new Database(":memory:");
  declared.exec(readFileSync(new URL("🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql", ANY), "utf8"));
  for (const {name} of declared.query("SELECT name FROM sqlite_schema WHERE type='table'").all() as {name: string}[]) {
    const columns = (database: Database) => database.query(`PRAGMA table_info(${name})`).all();
    expect(columns(projected)).toEqual(columns(declared));
    for (const row of (projected.query(`SELECT * FROM ${name}`) as unknown as {safeIntegers(on: boolean): {values(): unknown[][]}}).safeIntegers(true).values()) declared.query(`INSERT INTO ${name} VALUES(${row.map(() => "?").join(",")})`).run(...(row as never[]));
  }
  projected.close();
  expect(declared.query("PRAGMA foreign_key_check").all()).toEqual([]);
  return declared;
}

function relationalState(database: Database, state: any): void {
  const rows = (sql: string) => database.query(sql).all();
  const flag = (value: boolean) => (value ? 1 : 0);
  const {rule} = state;
  expect(rows("SELECT condition,mode,dangling,injective,steps,elements,matches FROM rewriting_rule")).toEqual([{condition: rule.condition ?? null, mode: rule.strategy.mode, dangling: rule.strategy.dangling, injective: flag(rule.strategy.injective), ...rule.strategy.limits}]);
  expect(rows("SELECT var,kind,role,forbidden_group,ensure FROM rewriting_node ORDER BY ordinal")).toEqual(rule.nodes.map((node: any) => ({var: node.var, kind: node.kind ?? null, role: node.role, forbidden_group: node.group ?? null, ensure: flag(node.ensure)})));
  expect(rows("SELECT n.var,p.port,p.direction FROM rewriting_port p JOIN rewriting_node n ON n.id=p.node_id ORDER BY n.ordinal,p.ordinal")).toEqual(rule.nodes.flatMap((node: any) => node.ports.map((port: any) => ({var: node.var, port: port.id, direction: port.direction ?? null}))));
  expect(rows("SELECT var,role,directed,source_node,source_port,target_node,target_port FROM rewriting_edge ORDER BY ordinal")).toEqual(rule.edges.map((edge: any) => ({var: edge.var, role: edge.role, directed: flag(edge.directed), source_node: edge.source.node, source_port: edge.source.port ?? null, target_node: edge.target.node, target_port: edge.target.port ?? null})));
  expect(rows("SELECT var,property,expression FROM rewriting_assignment ORDER BY ordinal")).toEqual(rule.assignments.map(({var: variable, property, expression}: any) => ({var: variable, property, expression})));
  expect(rows("SELECT name,kind FROM rewriting_parameter ORDER BY ordinal")).toEqual(rule.parameters.map(({name, kind}: any) => ({name, kind})));
  expect(rows("SELECT map_key FROM rewriting_binding ORDER BY map_key")).toEqual(Object.keys(state.parameterBindings).sort().map((key) => ({map_key: key})));
  expect(rows("SELECT map_key,x,y FROM rewriting_layout ORDER BY map_key")).toEqual(Object.keys(state.ruleLayout).sort().map((key) => {
    const number = (word: {bits: string}) => Buffer.from(word.bits, "hex").readDoubleBE();
    return {map_key: key, x: number(state.ruleLayout[key].x), y: number(state.ruleLayout[key].y)};
  }));
}

test("every mutation of the protocol has a vector", () => {
  const tagged = [...readFileSync(new URL("🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio", ANY), "utf8").matchAll(/^record (\S+) tag=/gm)].map((match) => match[1]!);
  expect(vectors.map((path) => path.split("/")[0]!.split("️").slice(1).join("️")).sort()).toEqual(tagged.sort());
});

for (const path of vectors) test(`rule vector ${path}`, async () => {
  const file = (name: string) => read(`${path}${name}/🔣️.json`, FIXTURES);
  const before = file("📸️snapshot/⬅️before"), after = file("📸️snapshot/➡️after"), mutation = file("🦠️mutation"), diff = file("🔺️diff");
  for (const snapshot of [before, after]) expect(validSnapshot(snapshot)).toBe(true);
  expect(validMutation(mutation)).toBe(true);
  expect(validDiff(diff)).toBe(true);
  const base = owner.parseRewritingJsonValue(before), expected = owner.parseRewritingJsonValue(after), typed = owner.parseRewritingMutationJsonValue(mutation);
  const {outcome, next} = replay(base, typed);
  expect(outcome.status).toBe(file("🎯️outcome").status);
  expect(outcome.diff).toEqual(owner.parseRewritingDiffJsonValue(diff));
  expect(next).toEqual(expected);
  expect(owner.applyRewritingDiff(base, owner.parseRewritingDiffJsonValue(diff))).toEqual(expected);
  expect(owner.applyRewritingDiff(next, owner.inverseRewritingDiff(base, outcome.diff))).toEqual(base);
  expect(restore(next, owner.mutationInverse(typed, base))).toEqual(base);
  const database = await relational(next);
  try {
    relationalState(database, after);
  } finally {
    database.close();
  }
});

const refusals = read("🚫️refusals/🔣️.json", FIXTURES);
for (const row of refusals.cases) test(`refusal: ${row.name}`, () => {
  const base = owner.parseRewritingJsonValue(refusals.before), mutation = row.mutation as owner.RewriteRuleMutation;
  const {outcome, next} = replay(base, mutation);
  expect({status: outcome.status, code: outcome.code}).toEqual({status: row.status, code: row.code});
  expect(next).toEqual(base);
  expect(owner.mutationInverse(mutation, base)).toEqual([]);
});

const commuting = read("🔀️commuting/🔣️.json", FIXTURES);
for (const [index, pair] of commuting.pairs.entries()) test(`commuting pair ${index}: ${pair.map((mutation: any) => mutation.mutation).join(" and ")}`, () => {
  const base = owner.parseRewritingJsonValue(commuting.before);
  for (const mutation of pair) expect(validMutation(mutation)).toBe(true);
  const [first, second] = pair.map((mutation: unknown) => owner.parseRewritingMutationJsonValue(mutation));
  const run = (order: owner.RewriteRuleMutation[]) => order.reduce((state, mutation) => {
    const {outcome, next} = replay(state, mutation);
    expect(outcome.status).toBe("applied");
    return next;
  }, base);
  expect(run([first!, second!])).toEqual(run([second!, first!]));
});
