import { expect, test } from "bun:test";
import { rowOfLoadFailureV1 } from "../🟦️.ts";
import cases from "./🔣️loader-fault.json" with { type: "json" };

test("promotion records the loader exception after Bun's source frame", () => {
 for (const { id, output, ...expected } of cases) {
  expect(rowOfLoadFailureV1(process.cwd(), output), id).toMatchObject(expected);
 }
});
