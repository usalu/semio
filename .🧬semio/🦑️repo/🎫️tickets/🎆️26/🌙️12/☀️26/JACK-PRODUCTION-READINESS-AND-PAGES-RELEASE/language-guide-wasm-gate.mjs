import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [siteInput, siteId, fixturePath] = process.argv.slice(2);
assert(siteInput && siteId && fixturePath);
const site = resolve(siteInput);
const manifest = await Bun.file(join(site, "semio-site.json")).json();
assert.equal(manifest.site, siteId);
for (const name of ["app.js", "trinity_jack_lsp.js", "trinity_jack_lsp_bg.wasm"]) {
  const relative = "try/" + name;
  const bytes = await readFile(join(site, relative));
  const row = manifest.files.find(file => file.path === relative);
  assert.equal(bytes.length, row.bytes);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), row.sha256);
}
const { guide } = await Bun.file(resolve(fixturePath)).json();
const { plainPreviewValue } = await import(pathToFileURL(join(site, "try/app.js")).href);
const { JackLspSession, initSync } = await import(pathToFileURL(join(site, "try/trinity_jack_lsp.js")).href);
initSync({ module: await readFile(join(site, "try/trinity_jack_lsp_bg.wasm")) });
const session = new JackLspSession();
let id = 0;
const rpc = (method, params) => {
  const [reply] = JSON.parse(session.handleMessageJson(JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params })));
  assert.equal(reply.error, undefined, JSON.stringify(reply.error));
  return reply.result;
};

const db = new Database(":memory:");
const statements = {
  "guide-pipeline": "SELECT DISTINCT value FROM json_each('[3,1,2,2]') WHERE value > 1 ORDER BY value LIMIT 1 OFFSET 1",
  "guide-optional": "WITH pieces(name) AS (VALUES ('core')), links(source,target) AS (SELECT '', '' WHERE 0) SELECT name, target FROM pieces LEFT JOIN links ON name = source",
  "guide-values": "SELECT json_array(1,null,3), json_object('label','core','active',json('true'))",
  "guide-parameters": "SELECT count(*) FROM json_each('[1,2,3]') WHERE value >= $minimum",
};
try {
  assert(rpc("initialize", { locale: "en", capabilities: {} }));
  assert.equal(rpc("jack/loadSnapshot", { json: JSON.stringify({ nodes: [{ id: "core", name: "core", kind: "Piece", properties: {} }], edges: [] }) }), null);
  for (const example of guide) {
    const { id, query, parameters, columns, rows } = example;
    const result = rpc("jack/runQuery", { source: query, locale: "en", ...(parameters ? { parameters } : {}) });
    assert.equal(result.results.length, 1, id);
    assert.deepEqual(result.results[0].columns, columns, id);
    assert.deepEqual(result.results[0].rows.map(row => row.map(plainPreviewValue)), rows, id);
    const sql = db.query(statements[id]);
    let oracle = parameters ? sql.values(Object.fromEntries(Object.entries(parameters).map(([key,value]) => ["$" + key, value]))) : sql.values();
    if (id === "guide-values") oracle = oracle.map(row => row.map(JSON.parse));
    assert.deepEqual(oracle, rows, id);
    console.log("PASS " + id);
  }
  console.log("Verified " + guide.length + " guide examples against " + manifest.site + " and SQLite.");
} finally {
  session.free();
  db.close();
}
