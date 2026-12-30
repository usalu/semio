/** 🧾️ Compares read-only replay of a replicated blocker stream with a SQLite record oracle. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
const {Blockers, Store} = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🟦️.ts")).href);
const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/🧫️fixtures/replica-replay.json", "utf8"));
const home = fileURLToPath(new URL("./🗑️generated/blocker-replay", import.meta.url));
mkdirSync(home, {recursive:true});
const hash = body => createHash("sha256").update(body).digest("hex");
const db = new Database(":memory:");
db.run("CREATE TABLE events(seq INTEGER PRIMARY KEY, body TEXT)");
for (let at=1; at<=3; at++) db.query("INSERT INTO events VALUES(?, ?)").run(at, JSON.stringify({at}));
try {
  for (const [at, row] of fixture.entries()) {
    const root = join(home, String(at));
    rmSync(root, {recursive:true, force:true});
    const reader = new Blockers(root, "fixture-reader");
    const path = join(reader.directory, "fixture-source.jsonl");
    new Store(path).append(Array.from({length:3}, (_, i) => ({id:`test-${i}`, kind:"fixture", data:JSON.stringify({at:i + 1})})));
    const full = readFileSync(path, "utf8").trimEnd().split("\n").map(line => line + "\n");
    const blob = full.slice(0, row.observed).join("");
    writeFileSync(path, blob);
    if (row.prior !== undefined) {
      const prefix = full.slice(0, row.prior).join("");
      const batch = full.slice(row.prior, row.prior + row.batch).join("");
      writeFileSync(path+".stage", JSON.stringify({schema:"semio.event.stage/1", priorExists:true,
        priorSize:Buffer.byteLength(prefix), priorChecksum:hash(row.prefixMismatch ? "unrelated" : prefix),
        batchSize:Buffer.byteLength(batch), batchChecksum:hash(row.batchMismatch ? "unrelated" : batch)})+"\n");
    }
    const before = readdirSync(reader.directory).sort().map(name => [name, readFileSync(join(reader.directory, name), "utf8")]);
    if (row.expected === null) {
      assert.throws(() => reader.events(), /corrupt event log/u, row.name);
    } else {
      const expected = db.query("SELECT seq AS sequence, body FROM events WHERE seq <= ? ORDER BY seq").all(row.expected)
        .map(row => ({sequence:row.sequence, data:JSON.parse(row.body)}));
      const actual = reader.events().map(({sequence,data})=>({sequence,data}));
      assert.deepEqual(actual, expected, row.name);
    }
    assert.deepEqual(readdirSync(reader.directory).sort().map(name=>[name,readFileSync(join(reader.directory,name),"utf8")]), before, row.name);
  }
  console.log(JSON.stringify({ cases: fixture.length, mutationsByReplicatedReader: 0 }));
} finally {
  db.close();
}
