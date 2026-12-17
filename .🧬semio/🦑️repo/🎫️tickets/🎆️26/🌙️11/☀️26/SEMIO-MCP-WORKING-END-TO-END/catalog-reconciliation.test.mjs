import assert from "node:assert/strict";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import { reconcileCatalog } from "./catalog-reconciliation.mjs";
import windowFixture from "./window-action-inventory-fixture.json" with { type: "json" };

const digest = "a".repeat(64);
const publishers = [
  { pluginId: "note", commands: ["note.match", "note.hidden", "note.foreign"].map(id => ({ id, kind: "action" })) },
  { pluginId: "bim", commands: [{ id: "bim.show", kind: "app-command" }] },
];
const entries = [
  { id: "note.match", owner: "note" },
  { id: "note.foreign", owner: null },
  { id: "bim.show", owner: "bim" },
  { id: "workspace.open", owner: "framework" },
];

test("reconciles by exact capability and owner, independently checked in SQLite", () => {
  const live = { catalogHash: digest, launch: "stock-config", entries };
  const result = reconcileCatalog({ publishers }, live);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE authored(id TEXT PRIMARY KEY, owner TEXT); CREATE TABLE live(id TEXT PRIMARY KEY, owner TEXT)");
    for (const { pluginId, commands } of publishers) {
      for (const { id } of commands) db.query("INSERT INTO authored VALUES (?,?)").run(id, pluginId);
    }
    for (const { id, owner } of entries) db.query("INSERT INTO live VALUES (?,?)").run(id, owner);
    const observed = db.query(`
      SELECT a.id, CASE WHEN l.id IS NULL THEN 'absent'
        WHEN a.owner=l.owner THEN 'matched' ELSE 'owner-mismatch' END AS status
      FROM authored a LEFT JOIN live l ON l.id=a.id ORDER BY a.id
    `).all();
    assert.deepEqual(result.commands.map(({ id, status }) => ({ id, status })), observed);
    assert.deepEqual(result.otherCatalogEntries, db.query(
      "SELECT live.id, live.owner FROM live LEFT JOIN authored USING(id) WHERE authored.id IS NULL ORDER BY live.id",
    ).all());
    assert.equal(result.catalogHash, digest);
    assert.equal(result.launch, "stock-config");
    assert.equal(result.commands.find(({ id }) => id === "note.foreign").observedOwner, null);
  } finally {
    db.close();
  }
});

test("rejects malformed or partial inventories and ambiguous IDs", () => {
  const live = { catalogHash: digest, launch: "stock-config", entries };
  assert.throws(() => reconcileCatalog({ publishers: [{ pluginId: "note", commands: "unknown" }] }, live), /command inventory/);
  assert.throws(() => reconcileCatalog({ publishers: [...publishers, publishers[0]] }, live), /Duplicate publisher/);
  assert.throws(() => reconcileCatalog({ publishers }, { ...live, entries: [...entries, entries[0]] }), /Duplicate observed/);
  assert.throws(() => reconcileCatalog({ publishers }, { ...live, catalogHash: "" }), /catalog hash/);
  assert.throws(() => reconcileCatalog({ publishers: [...publishers, { pluginId: "foreign", commands: [{ id: "note.match", kind: "action" }] }] }, live), /Conflicting authored owners/);
});

test("keeps all authored window locations when one qualified ID is observed", () => {
  const pluginId = windowFixture.manifest.pluginId;
  const commands = windowFixture.expected.map(([id, appId, windowKindId]) => ({
    id, appId, kind: windowKindId ? "window-action" : "action", ...(windowKindId ? { windowKindId } : {}),
  }));
  const entries = [{ id: "sample.first.open", owner: "sample" }];
  const output = reconcileCatalog({ publishers: [{ pluginId, commands }] }, { catalogHash: digest, launch: "stock-config", entries });
  assert.deepEqual(output.commands.filter(row => row.status === "matched").map(row => row.windowKindId ?? null), [null, "editor", "viewer"]);
  assert.deepEqual(output.commands.map(row => [row.id, row.appId, row.windowKindId ?? null]), windowFixture.expected);
  assert.deepEqual(output.otherCatalogEntries, []);
});
