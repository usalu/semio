import { expect, test } from "bun:test";
import { inputAppliedV1, inputRefusedV1, inputSupersededV1 } from "../🎯️input-ledger/🟦️.ts";
import { dispatchNaturalBindV1 } from "./receipt.ts";

test("binding requires the original instance's applied receipt", async () => {
  const original = { pluginId: "energy", instanceId: 7 }, replacement = { pluginId: "energy", instanceId: 8 };
  const dispatch = async (owner: typeof original) => owner === original ? inputAppliedV1(1) : inputRefusedV1(2, "owner-mismatch");
  await expect(dispatchNaturalBindV1(original, "select-weather-file", { value: "weather!s.stdio.epw@energyplus/*" }, dispatch)).resolves.toBeUndefined();
  await expect(dispatchNaturalBindV1(replacement, "select-weather-file", { value: "weather!s.stdio.epw@energyplus/*" }, dispatch)).rejects.toThrow("natural-file.bind-refused: owner-mismatch");
  await expect(dispatchNaturalBindV1(original, "select-weather-file", { value: "weather!s.stdio.epw@energyplus/*" }, async () => inputSupersededV1(1, 2))).rejects.toThrow("natural-file.bind-superseded");
});
