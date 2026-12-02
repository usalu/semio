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
