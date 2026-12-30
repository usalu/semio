/** 🛠️ Each program's view state names that program's tool. */
import { expect, test } from "vitest";
import { createToolRegistersV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1, type FocusedProgramV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { toolOfProgramV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const programs = law.programs as Record<string, FocusedProgramV1>;

for (const row of law.cases) test(row.name, () => {
  const registers = createToolRegistersV1();
  for (const [name, tool] of Object.entries(row.chosen as Record<string, string>)) registers.forApp(focusedProgramKeyV1(programs[name]!)).write(tool, null);
  const cell = registers.forApp(focusedProgramKeyV1(programs[row.focused]!));
  const focused = { cell, toolId: "shown" in row ? (row.shown as string) : cell.read().value };
  for (const [name, tool] of Object.entries(row.expected)) expect(toolOfProgramV1(registers, programs[name]!, focused) ?? null, name).toBe(tool);
});
