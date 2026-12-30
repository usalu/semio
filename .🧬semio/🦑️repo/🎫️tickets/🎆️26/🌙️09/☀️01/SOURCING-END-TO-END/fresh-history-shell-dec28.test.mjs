import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";
import scenarios from "./fresh-history-shell-cases-dec28.json" with { type: "json" };
import decoding from "./fresh-history-decode-cases-dec28.json" with { type: "json" };
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const { Base64DecodeCursor } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🚪️io/🔤️base64/🟦️.ts")));

const libraryRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary";
function sourceFunction(file, name) {
  const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const declaration = tree.statements.flatMap(node => ts.isFunctionDeclaration(node)
    ? [node, ...(node.body?.statements.filter(ts.isFunctionDeclaration) ?? [])] : []
  ).find(node => node.name?.text === name);
  assert.ok(declaration);
  return ts.transpile(declaration.getText().replace(/^export /u, ""), { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None });
}
const decode = new Function("Base64DecodeCursor", sourceFunction(libraryRoot + "/🪝️shell/🟦️.tsx", "decodeFreshHistoryV1") + "\nreturn decodeFreshHistoryV1;")(Base64DecodeCursor);

for (const row of decoding) test(`fresh history decode: ${row.name}`, async () => {
  const expected = Buffer.alloc(row.size ?? 0, 255), encoded = row.text ?? expected.toString("base64");
  let turns = 0, current = true;
  const result = decode("pk:" + encoded, () => current, async () => { turns++; if (row.cancel) current = false; });
  if (row.invalid || row.cancel) await assert.rejects(result);
  else assert.deepEqual(Buffer.from(await result), expected);
  if (row.yields !== undefined) assert.equal(turns, row.yields);
  if (row.minYields !== undefined) assert.ok(turns >= row.minYields);
});

const loadShell = new Function("host", "active", "state", "freshHistoryV1", "browserSession", "documentLibraryTextV1",
  "openInShell", "openBrowserDocumentV1", "console", "documentLibraryViewV1", "freshHistoryRunning", "decodeFreshHistoryV1",
  sourceFunction(libraryRoot + "/🪝️shell/🟦️.tsx", "startFreshHistoryV1") + "\nreturn startFreshHistoryV1;");
const freshHistoryV1 = new Function(sourceFunction(libraryRoot + "/🧭️session/🟦️.ts", "freshHistoryV1") + "\nreturn freshHistoryV1;")();

for (const scenario of scenarios) test(scenario.name, async () => {
  const calls = [], original = { id: "original", name: "Original", schema: "stock" };
  const expectedArchive = scenario.retire === "decode" ? Buffer.alloc(1048576, 255) : Buffer.from([255, 0, 7]), rows = new Map([[original.id, original]]);
  let current = true, notify, stored;
  const notified = new Promise(resolve => { notify = resolve; });
  const doc = { role: "editor", instanceId: 7, app: {}, handle: { exportAppMedia: async (instance, port) => {
    assert.equal(instance, 7);
    assert.equal(port, "fresh-history");
    calls.push("export");
    if (scenario.retire === "export") current = false;
    return { data: Buffer.from("pk:" + (scenario.retire === "malformed" ? "/x==" : expectedArchive.toString("base64"))) };
  } } };
  const host = {
    captureRevision: async (handle, app, instance, key) => {
      assert.deepEqual([handle, app, instance, key], [doc.handle, doc.app, doc.instanceId, original.id]);
      calls.push("capture");
      return () => current;
    },
    notify: key => { calls.push(key); notify(); },
  };
  const library = {
    list: async () => [...rows.values()],
    create: async () => { calls.push("create"); rows.set("copy", { id: "copy", schema: original.schema }); return "copy"; },
    remove: async key => { calls.push("remove"); assert.equal(key, "copy"); rows.delete(key); },
    purge: async key => { calls.push("purge"); assert.equal(key, "copy"); stored = undefined; },
  };
  const store = {
    references: async key => { calls.push("references"); assert.equal(key, original.id); return ["picture"]; },
    write: async (key, bytes, prior, { references, schema }) => {
      calls.push("write");
      assert.deepEqual([key, Buffer.from(bytes), prior, references, schema], ["copy", expectedArchive, null, ["picture"], "stock"]);
      if (scenario.retire === "write") current = false;
      if (scenario.retire === "refused") return { ok: false, reason: "refused" };
      stored = bytes;
      return { ok: true };
    },
  };
  const start = loadShell(host, doc, { activeId: original.id }, freshHistoryV1, async () => ({ library, store }), (_, key) => key,
    async (_name, signal, run) => {
      if (scenario.retire === "opening") current = false;
      return run({}, signal, async key => { calls.push("claim"); assert.equal(key, "copy"); });
    },
    async (_port, entry) => { calls.push("open"); assert.equal(entry.id, "copy"); if (scenario.retire === "open") throw new Error("opening refused"); },
    { error() {} }, { captureRevision: host.captureRevision }, false,
    (text, check) => decode(text, check, async () => { if (scenario.retire === "decode") current = false; }));
  start("en-US");
  if (scenario.retire === "repeat") start("en-US");
  await notified;
  assert.deepEqual(calls, scenario.calls);
  assert.equal(stored !== undefined, scenario.stored);
  assert.equal(rows.get(original.id), original);
  assert.equal(rows.has("copy"), scenario.stored);
});
