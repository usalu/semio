/** 🗂️ Sharding law of the schema document index: one shard per search root, equal to an independent Python oracle, and an edit changes exactly the shards of the roots whose tree contains it. */
import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { SCHEMA_INDEX_DIRECTORY, mutationSchemaDocumentIndexShardsProjection, schemaIndexShardPathV1, schemaIndexShardPlanV1 } from "../../🗂️schema-index/🟦️.ts";
import { applySchemaIndexShardsV1, staleSchemaIndexShardsV1 } from "../🔬️rust-package-commands/🟦️.ts";

type Entry = readonly [string, string, string?];
type Edit = { id: string; write: Entry[]; remove: string[]; changed: string[] };
const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🗂️schema-index-shards/🔣️.json", import.meta.url), "utf8")) as { files: Entry[]; expectedShards: Record<string, Record<string, string>>; edits: Edit[] };
const oracleScript = fileURLToPath(new URL("🐍️.py", import.meta.url));
const scratch = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR || tmpdir(), "schema-index-shards-"));
afterAll(() => { rmSync(scratch, { recursive: true, force: true }); });

const python = (() => { for (const name of ["python3", "python"]) { const found = Bun.which(name); if (found !== null) return found; } throw new Error("python is required for the schema index sharding oracle"); })();
let counter = 0;
const tree = (files: readonly Entry[]): string => { const root = join(scratch, `ws${counter++}`); mkdirSync(root, { recursive: true }); for (const entry of files) put(root, entry); return root; };
const put = (root: string, [path, id, body]: Entry): void => { const target = join(root, path); mkdirSync(dirname(target), { recursive: true }); writeFileSync(target, JSON.stringify({ $id: id, type: "object", ...(body === undefined ? {} : { description: body }) })); };
const actual = (root: string): Record<string, string> => Object.fromEntries(mutationSchemaDocumentIndexShardsProjection(root).map((shard) => [shard.path, shard.text]));
const oracle = (root: string): Record<string, string> => {
  const run = Bun.spawnSync([python, "-I", oracleScript, root, SCHEMA_INDEX_DIRECTORY], { stdout: "pipe", stderr: "pipe" });
  if (run.exitCode !== 0) throw new Error(run.stderr.toString());
  return JSON.parse(run.stdout.toString()) as Record<string, string>;
};
const changed = (before: Record<string, string>, after: Record<string, string>): string[] => [...new Set([...Object.keys(before), ...Object.keys(after)])].filter((path) => before[path] !== after[path]).sort();
const shardOf = (root: string): string => schemaIndexShardPathV1(root);

test("the shards are the hand-derived documents per root, byte-equal to the independent oracle", () => {
  const root = tree(fixture.files), shards = actual(root);
  expect(shards).toEqual(oracle(root));
  expect(Object.keys(shards).sort()).toEqual(Object.keys(fixture.expectedShards).map(shardOf).sort());
  for (const [searchRoot, documents] of Object.entries(fixture.expectedShards)) {
    const shard = JSON.parse(shards[shardOf(searchRoot)]!) as { schema: string; root: string; documents: Record<string, string> };
    expect(shard.root).toBe(searchRoot);
    expect(shard.documents).toEqual(documents);
  }
});

for (const edit of fixture.edits) test(`an edit changes exactly the shards of the roots containing it: ${edit.id}`, () => {
  const root = tree(fixture.files), before = actual(root), oracleBefore = oracle(root);
  for (const entry of edit.write) put(root, entry);
  for (const path of edit.remove) rmSync(join(root, path));
  const after = actual(root), expected = edit.changed.map(shardOf).sort();
  expect(changed(before, after)).toEqual(expected);
  expect(changed(oracleBefore, oracle(root))).toEqual(expected);
  expect(after).toEqual(oracle(root));
});

test("the plan names a shard no root owns as a stale removal; applying it prunes emptied directories and a second apply writes nothing", () => {
  const root = tree(fixture.files), orphan = `${SCHEMA_INDEX_DIRECTORY}/ghost/deeper/🧬️.json`;
  mkdirSync(dirname(join(root, orphan)), { recursive: true });
  writeFileSync(join(root, orphan), "{}\n");
  expect(schemaIndexShardPlanV1(root).staleRemovals).toEqual([orphan]);
  expect(staleSchemaIndexShardsV1(root).sort()).toEqual([...Object.keys(actual(root)), orphan].sort());
  const first = applySchemaIndexShardsV1(root);
  expect(first).toEqual({ written: Object.keys(fixture.expectedShards).length, unchanged: 0, removed: 1 });
  expect(existsSync(join(root, SCHEMA_INDEX_DIRECTORY, "ghost"))).toBe(false);
  expect(staleSchemaIndexShardsV1(root)).toEqual([]);
  expect(applySchemaIndexShardsV1(root)).toEqual({ written: 0, unchanged: Object.keys(fixture.expectedShards).length, removed: 0 });
});

test("the check is per shard: one outdated or missing shard is the only stale path", () => {
  const root = tree(fixture.files);
  applySchemaIndexShardsV1(root);
  const target = join(root, shardOf("🧰️framework/🔨️modules/alpha")), other = join(root, shardOf("✏️s/🔌️plugins/p2"));
  writeFileSync(target, `${readFileSync(target, "utf8")} `);
  expect(staleSchemaIndexShardsV1(root)).toEqual([shardOf("🧰️framework/🔨️modules/alpha")]);
  rmSync(other);
  expect(staleSchemaIndexShardsV1(root)).toEqual([shardOf("✏️s/🔌️plugins/p2"), shardOf("🧰️framework/🔨️modules/alpha")].sort());
});
