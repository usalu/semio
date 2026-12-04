import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import { hubArchiveArgumentsV1 } from "../../../../../../../🌎️hub/🧪️testing/💾️backup-restore/📦️archive/🟦️.ts";

const destination = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const root = await mkdtemp(join(destination, "hub-archive-"));
const original = join(root, "origin", "data");
const restored = join(root, "restore", "data");
const originalLogs = join(root, "origin", "log");
const restoredLogs = join(root, "restore", "log");
const archive = join(originalLogs, "backup.tar");
await Promise.all([original, restored, originalLogs, restoredLogs].map(directory => mkdir(directory, { recursive: true })));
const records = await Bun.file(new URL("./hub-archive-fixture.json", import.meta.url)).json();
for (const row of records) assert.match(row.hex, /^(?:[0-9A-F]{2})*$/u);

const dbFile = "directory.sqlite3";
const originalDb = new Database(join(original, dbFile), { create: true });
try {
  originalDb.exec("PRAGMA journal_mode=WAL; CREATE TABLE edit(id TEXT PRIMARY KEY, payload BLOB NOT NULL)");
  originalDb.transaction(() => {
    const insert = originalDb.query("INSERT INTO edit VALUES (?, ?)");
    for (const row of records) insert.run(row.id, Buffer.from(row.hex, "hex"));
  })();
} finally {
  originalDb.close();
}

const nested = "📁️workspace";
await mkdir(join(original, nested));
await writeFile(join(original, nested, "state.json"), JSON.stringify({ records: records.length }), { flag: "wx" });

async function digestInventory(directory, prefix = "") {
  const contents = {};
  for (const row of await readdir(directory, { withFileTypes: true })) {
    const logical = prefix + row.name;
    const path = join(directory, row.name);
    if (row.isDirectory()) Object.assign(contents, await digestInventory(path, logical + "/"));
    else {
      assert.ok(row.isFile());
      contents[logical] = Bun.CryptoHasher.hash("sha256", await Bun.file(path).bytes(), "hex");
    }
  }
  return contents;
}

async function archiveStep(operation, cwd, data) {
  const args = hubArchiveArgumentsV1(operation, cwd, archive, data);
  const process = Bun.spawn(["repo", "tools", "exec", "--light", "tar", "--", ...args], { cwd, stdout: "inherit", stderr: "inherit" });
  assert.equal(await process.exited, 0, operation + " failed");
}

const before = await digestInventory(original);
await archiveStep("create", originalLogs, original);
await archiveStep("restore", restoredLogs, restored);
assert.deepEqual(await digestInventory(restored), before);
const recoveredDb = new Database(join(restored, dbFile), { readonly: true });
try {
  assert.deepEqual(recoveredDb.query("PRAGMA integrity_check").all(), [{ integrity_check: "ok" }]);
  assert.deepEqual(recoveredDb.query("SELECT id, hex(payload) AS hex FROM edit ORDER BY id").all(), records);
} finally {
  recoveredDb.close();
}
console.log(JSON.stringify({ root, archiveBytes: (await stat(archive)).size, identicalFiles: Object.keys(before), restoredRecords: records.length, integrity: "ok" }));
