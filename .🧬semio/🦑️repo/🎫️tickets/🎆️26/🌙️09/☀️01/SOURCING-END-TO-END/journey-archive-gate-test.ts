import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { instrumentArchiveGate } from "./journey-archive-gate.ts";
const require = createRequire(`${process.cwd()}/package.json`);
const ts = require("typescript") as typeof import("typescript");
const { transformWithEsbuild } = await import("vite");
const cases = [
  { source: `class ArchiveTransfer { async drive(answer, signal, host, step, completed, progress) { documentArchiveLoadReplyV1(); progress?.(answer.status); if (step.outcome.kind === "ready") return { completed }; } }`, kind: "driver" },
  { source: `async function applyLoadDocumentEffect(effect) { hostDocumentCancellationSignal(); const origin = effect.operationOrigin; }`, kind: "effect" },
] as const;
for (const fixture of cases) {
  const result = instrumentArchiveGate(fixture.source);
  assert.equal(result?.kind, fixture.kind);
  const parsed = ts.createSourceFile("gate.js", result!.source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  assert.deepEqual((parsed as typeof parsed & { parseDiagnostics: unknown[] }).parseDiagnostics, []);
  new Function(result!.source);
}
assert.equal(instrumentArchiveGate("const other = 1;"), undefined);
assert.throws(() => instrumentArchiveGate(cases[0].source.replace("progress?.(answer.status);", "")), /seam changed/);
assert.throws(() => instrumentArchiveGate(cases[1].source + cases[1].source), /seam changed/);
for (const [file, kind] of [
  ["🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts", "driver"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts", "effect"],
] as const) {
  const source = readFileSync(file, "utf8");
  const outputs = [
    ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText,
    (await transformWithEsbuild(source, file, { loader: "ts", target: "esnext" })).code,
  ];
  for (const js of outputs) {
    const result = instrumentArchiveGate(js);
    assert.equal(result?.kind, kind);
    const parsed = ts.createSourceFile(file + ".js", result!.source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
    assert.deepEqual((parsed as typeof parsed & { parseDiagnostics: unknown[] }).parseDiagnostics, []);
  }
}
console.log("archive gate parser fixtures passed");
