/** 🛠️ Destination mode tool retention, checked against JSON Schema. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./🔣️.json";
import { activeToolForModeV1 } from "../../🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/mode-tools.ts";

test("retains only tools declared by the destination mode", () => {
  const ajv = new Ajv2020();
  for (const row of fixture.cases) {
    const mode = fixture.modes.find((entry) => entry.id === row.mode);
    const tools = mode?.tools ?? [];
    const valid = ajv.validate({ type: "string", enum: tools.length ? tools : [null] }, row.active);
    const reference = valid ? row.active : null;
    expect(reference).toBe(row.expected);
    expect(activeToolForModeV1(fixture.modes, row.mode, row.active)).toBe(reference);
  }
});
