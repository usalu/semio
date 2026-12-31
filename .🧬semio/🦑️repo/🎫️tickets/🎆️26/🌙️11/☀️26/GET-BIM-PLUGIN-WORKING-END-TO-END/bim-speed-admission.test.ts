import { expect, test } from "bun:test";
import vector from "./bim-speed-admission.json";
import { runSpeedModelV1 } from "./bim-speed-run.ts";

test("the actual speed child goes through repository capacity and propagates failure", async () => {
  const calls: string[][] = [];
  const launch = async (args: string[]) => { calls.push(args); return 0; };
  await runSpeedModelV1(vector.script, vector.origin, vector.model, vector.output, launch);
  expect(calls).toEqual([vector.command]);
  await expect(runSpeedModelV1(vector.script, vector.origin, vector.model, vector.output, async () => 75)).rejects.toThrow("Speed execution failed: house");
});
