/** 🎟️ Check the admitted-child vectors with Ajv and SQLite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const [owner, ajv] = process.argv.slice(2);
const read = async relative => JSON.parse(await readFile(owner + "/" + relative, "utf8"));
const [{ default: Ajv }, host, child, rows] = await Promise.all([
  import(pathToFileURL(ajv).href), read("../../🧬️schema/🔣️.json"), read("🧬️schema/🔣️.json"), read("🧪️tests/🔣️.json"),
]);
const contract = new Ajv({allowUnionTypes: true}).addSchema(host).addSchema(child);
const check = contract.compile({$ref: child.$id + "#/definitions/Case"});
const sql = new Database(":memory:", {strict:true});
try {
  const match = sql.query(
    "SELECT :issued=:live AND :live=:plan AND :min_memory BETWEEN 1 AND :memory AND :min_cpu BETWEEN 1 AND :cpu"
    +" AND :cpu=:plan_cpu AND :jobs=:plan_jobs AND :memory=:plan_memory AND :retained=1 AS allowed",
  );
  for (const row of rows) {
    assert(check(row), JSON.stringify(check.errors));
    const r = row.reservation;
    const binds = {issued:row.issued,live:r?.id??null,plan:row.plan.id,min_memory:row.minimum.memory,min_cpu:row.minimum.cpu,
      memory:r?.reservedMegabytes??0,cpu:r?.cpu??0,jobs:r?.jobs??0,plan_cpu:row.plan.cpu,plan_jobs:row.plan.jobs,
      plan_memory:row.plan.memoryMegabytes,retained:r?.retainReservation?1:0};
    const verdict = row.stop ?? (match.get(binds).allowed ? "spawn" : "unavailable");
    assert.equal(verdict, row.expected, row.id);
  }
  console.log(JSON.stringify({cases: rows.length, ajv: true, sqlite: true}));
} finally { sql.close(); }
