/** 🖱️ A window's readers answer the registers as they are at the moment of the input, pending inputs included. */
import { expect, test } from "vitest";
import { beginActiveInput } from "../../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { windowInputReadersV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("readers follow the registers and their open inputs", () => {
  for (const row of law.cases) {
    const cell = (value: string | null) => ({ read: () => ({ value, generation: 1 }) });
    const cells = { utility: cell(row.utility), tool: cell(row.tool) };
    const readers = windowInputReadersV1(cells.utility, cells.tool);
    for (const name of row.opened) beginActiveInput(cells[name as "utility" | "tool"]);
    const utility = readers.readWindowUtility(), tool = readers.readTool();
    expect({ utility: [utility.value, utility.pending], tool: [tool.value, tool.pending] }).toEqual(row.read);
  }
});
