import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./browser-toolchain.json" with { type: "json" };
import { prepareWgpuBrowserRendererToolsV1 } from "../🛠️tooling/🟦️.ts";

test("WGPU admits only the pinned browser toolchain before its selected profile optimizer", async () => {
  const oracle = new Database(":memory:");
  try {
    const expected = oracle.query<{ action: string }, [string, number]>(`
      SELECT 'browser-wasm' AS action
      UNION ALL SELECT 'binaryen' FROM (SELECT ?1 AS mode, ?2 AS refused)
      WHERE mode = 'release' AND refused = 0
    `);
    for (const row of cases) {
      const recorded: string[] = [];
      expect(expected.all(row.profile, Number(row.refuseBinding)).map(value => value.action)).toEqual(row.expected);
      const binding = async () => {
        recorded.push("browser-wasm");
        if (row.refuseBinding) throw Error("Pinned binding refused");
      };
      const optimizer = async () => { recorded.push("binaryen"); };
      const result = prepareWgpuBrowserRendererToolsV1(row.profile as "prototype" | "release", binding, optimizer);
      if (row.refuseBinding) await expect(result).rejects.toThrow("Pinned binding refused");
      else await result;
      expect(recorded).toEqual(row.expected);
    }
  } finally { oracle.close(); }
});
