import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import ts from "typescript";
import cases from "./run-host-membership.json";

test("ready receipt accepts only its actual live run and host", () => {
 const source = ts.createSourceFile("hub.ts", readFileSync(new URL("../../🏃️execution/🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
 const fn = source.statements.find((node) => ts.isFunctionDeclaration(node) && node.name?.text === "requireLocalHubRunHostV1");
 expect(fn).toBeDefined();
 const code = ts.transpileModule(fn!.getText(source), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText.replace("export ", "");
 const db = new Database(":memory:");
 try { for (const row of cases) {
  const host = {}, run = {}, own = {}, foreign = {};
  const localHubRunsV1 = new WeakMap([[run, { host: row.same ? own : foreign }]]);
  const requireLocalHubHostV1 = () => { if (!row.hostLive) throw Error("host"); return own; };
  const requireLocalHubRunV1 = () => { if (!row.runLive) throw Error("run"); };
  const check = new Function("requireLocalHubHostV1", "requireLocalHubRunV1", "localHubRunsV1", code + "; return requireLocalHubRunHostV1;")(requireLocalHubHostV1, requireLocalHubRunV1, localHubRunsV1);
  const oracle = Boolean(db.query("select ?1 and ?2 and ?3").values(row.hostLive, row.runLive, row.same)[0]![0]);
  expect(oracle).toBe(row.accept);
  if (oracle) expect(() => check(host, run)).not.toThrow(); else expect(() => check(host, run)).toThrow();
 } } finally { db.close(); }
});
