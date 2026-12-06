/** 📜 Compare the closed admission preemption law with Ajv and SQLite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const [owner, ajv] = process.argv.slice(2);
const read = async relative => JSON.parse(await readFile(owner + "/" + relative, "utf8"));
const [{ default: Ajv }, schema, rows] = await Promise.all([
  import(pathToFileURL(ajv).href), read("🧬️schema/🔣️.json"), read("🧪️tests/🔣️.json"),
]);
const validate = new Ajv().addSchema(schema).compile({$ref:schema.$id+"#/definitions/Preemption"});
const database = new Database(":memory:", {strict:true});
try {
  const match=database.query("SELECT :id=:wanted_id AND :pid=:wanted_pid AND :startMs=:wanted_start AND :bootAtMs=:wanted_boot AND :admittedAtMs=:wanted_admit AND :atMs>=:wanted_admit AS owned");
  for (const row of rows.cases) {
    const marker = row.marker;
    const valid = validate(marker);
    const permits = row.operation === "closed" ? valid : valid && Boolean(match.get({
      id:marker.id, pid:marker.pid, startMs:marker.startMs, bootAtMs:marker.bootAtMs, admittedAtMs:marker.admittedAtMs, atMs:marker.atMs,
      wanted_id:rows.identity.id, wanted_pid:rows.identity.pid, wanted_start:rows.identity.startMs,
      wanted_boot:rows.identity.bootAtMs, wanted_admit:rows.identity.admittedAtMs,
    }).owned);
    assert.equal(permits,row.expected,row.name);
  }
  console.log(JSON.stringify({cases:rows.cases.length,ajv:true,sqlite:true}));
} finally {database.close();}
