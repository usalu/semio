import {test, expect} from "bun:test";
import vectors from "./diagnostics.json" with {type:"json"};
import {BoundedDiagnosticsV1} from "../🟦️.ts";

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
  expect(rows.length).toBeLessThanOrEqual(81);
  const overlap = new BoundedDiagnosticsV1(null, () => {}, 0, 40);
  overlap.line("error[E3000]: overlap");
  overlap.line("  --> overlap.rs:1:1");
  expect(overlap.finish(true, null).filter(line => line.includes("E3000"))).toHaveLength(1);
});
