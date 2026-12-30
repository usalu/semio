import { expect, test } from "bun:test";
import { dispatchNaturalBindV1 } from "./receipt.ts";

test("binding requires the original instance's applied receipt", async () => {
  const original = { pluginId: "energy", instanceId: 7 }, replacement = { pluginId: "energy", instanceId: 8 };
  const dispatch = async (owner: typeof original) => ({ kind: owner === original ? "applied" : "refused" });
  await expect(dispatchNaturalBindV1(original, "select-weather-file", { value: "weather!s.stdio.epw@energyplus/*" }, dispatch)).resolves.toBeUndefined();
  await expect(dispatchNaturalBindV1(replacement, "select-weather-file", { value: "weather!s.stdio.epw@energyplus/*" }, dispatch)).rejects.toThrow("natural-file.bind-refused");
});
