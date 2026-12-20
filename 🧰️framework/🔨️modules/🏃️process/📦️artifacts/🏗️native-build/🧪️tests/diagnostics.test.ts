import {test, expect} from "bun:test";
import terminalVectors from "./diagnostics-terminal.json" with {type:"json"};
import vectors from "./diagnostics.json" with {type:"json"};
import {BoundedDiagnosticsV1,cargoArtifactDiskFullEvidenceV1} from "../🟦️.ts";
import {nativeBuildDiagnosticLinesV1} from "../📣️diagnostics/🟦️.ts";
import tempfailVectors from "../🎟️admission/🧪️tests/⌛️deadlines/tempfail.json" with {type:"json"};

test("Cargo JSON compiler errors retain their attribution", () => {
  for (const vector of vectors) {
    const shown: string[] = [];
    const diagnostics = new BoundedDiagnosticsV1(null, line => shown.push(line), 0, 5);
    diagnostics.compilerMessage(vector.message);
    if (vector.exit) diagnostics.processExit(vector.exit.code, vector.exit.signal);
    expect(diagnostics.failureReason ?? null).toBe(vector.expected);
    if (vector.expected?.startsWith("error")) expect(diagnostics.finish(true, null).join("\n")).toContain(vector.expected);
    else expect(diagnostics.finish(true, null)).toEqual([]);
  }
});

test("bounded projection preserves multiple historical compiler error blocks", async () => {
  const {default: fixture} = await import("./diagnostic-projection.json");
  const diagnostics = new BoundedDiagnosticsV1(null, () => {}, 0, 200);
  for (const [index, block] of fixture.blocks.entries()) {
    for (let i = 0; i < fixture.warningCount; i++) diagnostics.line(`warning ${index}: ${i}`);
    diagnostics.compilerMessage({reason: "compiler-message", message: {level: "error", rendered: block.join("\n") + "\n"}});
  }
  for (let i = 0; i < fixture.warningCount; i++) diagnostics.line(`tail warning: ${i}`);
  const rows = diagnostics.finish(true, null);
  let previous = -1;
  for (const block of fixture.blocks) {
    const at = rows.indexOf(block[0], previous + 1);
    expect(at).toBeGreaterThan(previous);
    expect(rows.slice(at, at + block.length)).toEqual(block);
    previous = at;
  }
  expect(rows.length).toBeLessThanOrEqual(401);
  expect(rows.slice(-200)).toEqual(Array.from({length: 200}, (_, i) => `tail warning: ${i + 50}`));
});

test("error selection stays bounded and does not repeat the tail", () => {
  const diagnostics = new BoundedDiagnosticsV1(null, () => {}, 0, 40);
  diagnostics.line("error[E1000]: oversized");
  for (let i = 0; i < 80; i++) diagnostics.line(`  detail ${i}`);
  diagnostics.line("warning: unrelated");
  diagnostics.line("error[E2000]: later");
  diagnostics.line("  --> later.rs:1:1");
  for (let i = 0; i < 80; i++) diagnostics.line(`tail ${i}`);
  const rows = diagnostics.finish(true, null);
  expect(rows).toContain("error[E1000]: oversized");
  expect(rows).toContain("error[E2000]: later");
  expect(rows.length).toBe(40 + 40 + nativeBuildDiagnosticLinesV1("diagnosticsHidden", {count: diagnostics.suppressed, path: ""}).length);
  const overlap = new BoundedDiagnosticsV1(null, () => {}, 0, 40);
  overlap.line("error[E3000]: overlap");
  overlap.line("  --> overlap.rs:1:1");
  expect(overlap.finish(true, null).filter(line => line.includes("E3000"))).toHaveLength(1);
});

test("a run that failed only on tempfail units says so, a real compiler error and a warden cancellation win", () => {
  for (const row of tempfailVectors.reasons) for (const live of [0, 10]) {
    const diagnostics = new BoundedDiagnosticsV1(null, () => {}, live, 5);
    for (const line of row.lines) diagnostics.line(line);
    expect(diagnostics.failureReason ?? null, row.name).toBe(row.expected);
  }
});

test("a full disk in any diagnostic line yields typed evidence unless the run was cancelled or never launched", () => {
  for (const [lines, cancelled, launchFailed, expected] of [[["error: failed to write: No space left on device (os error 28)"], false, false, true], [["warning: x", "ENOSPC"], false, false, true], [["error[E0425]: no"], false, false, false], [["No space left on device"], true, false, false], [["No space left on device"], false, true, false]] as const) {
    const diagnostics = new BoundedDiagnosticsV1(null, () => {}, 0, 5);
    for (const line of lines) diagnostics.line(line);
    expect(diagnostics.diskFull).toBe(lines.some(line => /ENOSPC|No space left/u.test(line)));
    expect(cargoArtifactDiskFullEvidenceV1(diagnostics, cancelled, launchFailed) !== undefined).toBe(expected);
  }
});

test("terminal Cargo observation remains in the bounded log", async () => {
  const {mkdtempSync,openSync,readFileSync,closeSync,rmSync} = await import("node:fs");
  const {tmpdir} = await import("node:os");
  const {join} = await import("node:path");
  const dir=mkdtempSync(join(tmpdir(),"cargo-terminal-"));
  try { for(const row of terminalVectors) { const path=join(dir,"cargo.log"),fd=openSync(path,"w");const diagnostics=new BoundedDiagnosticsV1(fd,()=>{},0,1,1);diagnostics.line("long output");diagnostics.processExit(row.code,row.signal);diagnostics.persistExit();closeSync(fd);const terminal=JSON.parse(readFileSync(path,"utf8").split("\n").find(line=>line.startsWith("{\"cargoExit\""))!);expect(terminal.cargoExit).toEqual(row); } } finally { rmSync(dir,{recursive:true,force:true}); }
});
