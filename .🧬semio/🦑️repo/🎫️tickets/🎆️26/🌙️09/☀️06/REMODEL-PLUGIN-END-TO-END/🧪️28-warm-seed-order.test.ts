import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { closeSync, openSync, readFileSync, unlinkSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import fixtures from "./🧪️28-warm-seed-order.json";

const source = readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts", "utf8");
const tree = ts.createSourceFile("settlement.ts", source, ts.ScriptTarget.Latest, true);
const settle = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "settleJavascriptDependencyStoreFrameV1")!;

for (const fixture of fixtures.cases) test(fixture.kind, async () => {
  const events: string[] = [];
  const frames = new WeakMap<object, unknown>();
  const run = new Function(
    "requireJavascriptDependencyStoreFrameV1", "javascriptDependencyStoreFramesV1", "retainedJavascriptDependencyStoreCustodyV1",
    ts.transpileModule(settle.getText(tree), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText + "\nreturn settleJavascriptDependencyStoreFrameV1;",
  )(() => {}, frames, new Set());
  const lock = join(import.meta.dir, "🗑️generated", "28", "seed-order-" + fixture.kind + "-" + process.pid);
  closeSync(openSync(lock, "wx"));
  let pinned = true;
  const seed = async () => {
    events.push("seed");
    expect(pinned).toBe(true);
    expect(frames.has(frame.store)).toBe(false);
    closeSync(openSync(lock, "wx"));
    events.push("next-writer");
  };
  const frame = {
    store: { recheck: async () => events.push("recheck") },
    gate: { release: () => events.push("bindings") },
    build: { release: () => {
      events.push("build");
      if (fixture.kind === "writer-release-failed") throw Error("build release failure");
      unlinkSync(lock);
    } },
    pins: [{ release: () => { pinned = false; events.push("pin"); } }],
    seedFleet: ["ready","claim-with-seed","writer-release-failed"].includes(fixture.kind) ? seed : undefined,
    fleetClaims: fixture.kind.startsWith("claim-") ? new Map([["generation", { release: async () => {
      events.push("claim");
      expect(pinned).toBe(true);
    } }]]) : undefined,
    stop: new AbortController(), live: true, accepting: true, pending: new Set(), failures: [],
  };
  frames.set(frame.store, frame);
  try {
    try {
      expect(await run(frame, async () => {
        events.push("body");
        if (fixture.kind === "failed" || fixture.kind === "claim-on-failure") throw Error("body failure");
        return 42;
      })).toBe(42);
      events.push("done");
    } catch (error) {
      if (fixture.events.at(-1) === "done") throw error;
      events.push("failed");
    }
    expect(events).toEqual(fixture.events);
    const db = new Database(":memory:");
    try {
      db.exec("create table event(pos integer, name text)");
      events.forEach((value, index) => db.run("insert into event values(?,?)", [index, value]));
      const bad = db.query("select count(*) as n from event s join event b on b.name='build' join event p on p.name='pin' where s.name='seed' and (s.pos<=b.pos or s.pos>=p.pos)").get();
      expect(bad).toEqual({ n: 0 });
    } finally { db.close(); }
  } finally { try { unlinkSync(lock); } catch {} }
});
