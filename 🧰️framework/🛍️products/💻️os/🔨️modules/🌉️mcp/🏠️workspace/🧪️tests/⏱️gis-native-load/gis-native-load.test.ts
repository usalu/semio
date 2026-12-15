import { expect, test } from "bun:test";
import Ajv from "ajv";
import law from "./🧫️fixtures/gis-native-load.json";
import schema from "./🧫️fixtures/gis-native-load.schema.json";

const ORDER = ["unfinished", "steps-per-pack-byte", "turns-per-kib", "slices-per-step", "drive-steps-per-step", "fuel-per-pack-byte"] as const;

type Counts = (typeof law.laws)[number]["counts"];

function broken(counts: Counts): string[] {
  const steps = Math.max(counts.steps, 1);
  const kib = counts.packBytes / 1024;
  const over: Record<(typeof ORDER)[number], boolean> = {
    "unfinished": !counts.finished,
    "steps-per-pack-byte": counts.steps / counts.packBytes > law.budgets.maxStepsPerPackByte,
    "turns-per-kib": counts.turns / kib > law.budgets.maxTurnsPerKiB,
    "slices-per-step": counts.slices / steps > law.budgets.maxSlicesPerStep,
    "drive-steps-per-step": counts.driveSteps / steps > law.budgets.maxDriveStepsPerStep,
    "fuel-per-pack-byte": counts.fuel / counts.packBytes > law.budgets.maxFuelPerPackByte,
  };
  return ORDER.filter((name) => over[name]);
}

test("the GIS native load fixture validates against its schema", () => {
  const ajv = new Ajv({ strict: true });
  expect(ajv.validate(schema, law)).toBe(true);
});

test("an independent reducer reproduces every GIS native load verdict", () => {
  for (const row of law.laws) expect(broken(row.counts), row.id).toEqual(row.violations);
});
