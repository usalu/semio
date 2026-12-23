/** 🪜️ Contract: the headroom a stage writer must find follows from its input and what stages of its name were measured to write, and stays the whole allocation without a measurement; Python decides the same.
 * @see ../🧬️schema/🔣️.json */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { readStageGrowthV1, recordStageGrowthV1, stageHeadroomBytesV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/stage-headroom.json" with { type: "json" };

const MiB = 1024 ** 2;

test("stage headroom follows the measured growth of its stage, as the independent model says", () => {
  const root = mkdtempSync(join(tmpdir(), "stage-headroom-"));
  try {
    const needs = fixture.cases.map((row, index) => {
      const stage = `stage-${index}`;
      for (const [growth, input] of row.samples as [number, number][]) recordStageGrowthV1(root, stage, { growthBytes: growth * MiB, inputBytes: input * MiB }, 1);
      const need = stageHeadroomBytesV1({ inputBytes: row.inputMiB * MiB, allocationBytes: fixture.allocationMiB * MiB, samples: readStageGrowthV1(root).get(stage) ?? [] });
      expect(need, row.name).toBe(row.expectedMiB * MiB);
      return need;
    });
    const file = (name: string) => fileURLToPath(new URL(name, import.meta.url));
    const model = spawnSync(testPythonV1() ?? "python3", ["-I", file("./🐍️oracle/🪜️stage-headroom.py"), file("./🧫️fixtures/stage-headroom.json"), file("../🧬️schema/🔣️.json")], { encoding: "utf8" });
    expect(model.status, model.stderr).toBe(0);
    expect(JSON.parse(model.stdout)).toEqual(needs);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
