/** 🧪 Exercises the sealed helper itself against neutral sequencing vectors and a SQLite oracle. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import vectors from "./🧫️staged-import-lane.json";
import schema from "./🧫️staged-import-lane.schema.json";
const root = join(process.env.HOME ?? "", ".rb/o/9832/c/8fee71f62341");
const file = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts");
const source = await readFile(file, "utf8"), from = source.indexOf("const IMPORT_RERUN_LIMIT = 8;"), to = source.indexOf("/**\n * 📦️ Loads a pack", from);
if (from < 0 || to < 0) throw Error("sealed source anchors missing");
const compiled = new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(from, to));
const create = new Function("beginDispatchedOperationTaskV1", "startedTypedOperationV1", "typedOperationCancellationActionV1", "backgroundWorkOvertakenV1", compiled + "\nreturn dispatchOwnedImportV1;");
const tick = () => new Promise(resolve => setTimeout(resolve, 0));
for (const row of vectors) test(row.name, async () => {
  expect(new Ajv().validate(schema, vectors)).toBe(true);
  const db = new Database(":memory:");
  db.run("CREATE TABLE observations (phase TEXT NOT NULL, count INTEGER NOT NULL)");
  const gate = Promise.withResolvers<unknown>(), firstAbort = new AbortController();
  let calls = 0, cancels = 0, work = 0;
  const begin = () => ({ cancel: () => { cancels++; }, admit: () => {}, end: () => {} });
  const readStarted = (value: any) => value?.operationId ? { operation: BigInt(value.operationId), generationValue: 1n } : undefined;
  const run = create(begin, readStarted, () => ({}), (code: string) => code === "interactive-job.stale");
  const core = { sessionWorkRef: { current: { begin: () => { work++; return () => { work--; }; } } }, operationRevealDelay: 1, onActionRef: { current: async () => ({ kind: "applied" }) }, documentTransferRef: { current: { notifyDocumentTransfer: () => {} } }, awaitOperationSettle: (_handle: unknown, _instance: number, _op: bigint, signal: AbortSignal) => Promise.race([gate.promise, new Promise(resolve => signal.addEventListener("abort", () => resolve(null), { once: true }))]) };
  const handle = { subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "p", instanceId: 1, app: { controllerId: "c" } };
  const request = (signal: AbortSignal, first: boolean) => ({ core, handle, session, effectOwner: {}, current: () => true, title: "fixture", action: "importFramePayload", signal, apply: async () => {}, dispatch: async (sink: (response: unknown, target: unknown) => Promise<void>) => { calls++; await sink({ output: first && row.first === "empty" ? {} : { operationId: String(calls) } }, {}); } });
  try {
    await run(request(firstAbort.signal, true));
    const next = run(request(new AbortController().signal, false));
    await tick();
    db.query("INSERT INTO observations VALUES (?, ?)").run("before", calls);
    expect(calls).toBe(row.before);
    if (row.settle === "terminal") gate.resolve({});
    if (row.settle === "null") gate.resolve(null);
    if (row.settle === "abort") firstAbort.abort();
    await next; await tick();
    db.query("INSERT INTO observations VALUES (?, ?)").run("after", calls);
    expect(calls).toBe(row.after);
    const actual = db.query("SELECT count FROM observations ORDER BY rowid").all() as { count: number }[];
    const expected = db.query("SELECT CASE WHEN ? = ? THEN 2 ELSE 1 END AS before, 2 AS after").get(row.first, "empty") as { before: number; after: number };
    expect(actual.map(value => value.count)).toEqual([expected.before, expected.after]);
    if (row.settle === "abort") expect(cancels).toBe(0);
  } finally { gate.resolve({}); await tick(); db.close(); }
});
