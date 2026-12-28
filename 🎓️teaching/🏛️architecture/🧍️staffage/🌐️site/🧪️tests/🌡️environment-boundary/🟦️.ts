/** 🌡️ Startup environment settings do not pull in the catalog validator.
 * @see ./🥒️.feature */
import { resolve } from "node:path";
import { build } from "esbuild";
import { expect, it } from "vitest";
import type { Asset, EnvironmentPreset } from "../../../🧬️schema/🟦️.ts";
import { resolveThermalEnvironment } from "../../../🔨️modules/🌡️thermal/🎯️reference/🟦️.ts";

it("keeps catalog validation and volume rules out of browser environment settings", async () => {
  const staffage = resolve(import.meta.dirname, "../../..");
  const result = await build({
    entryPoints: [resolve(staffage, "🎯️targets/⚛️react/🔨️modules/🌤️environments/🟦️.ts")],
    alias: { "@teaching/staffage": resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts") },
    bundle: true, write: false, metafile: true, format: "esm", platform: "browser", external: ["node:*"]
  });
  const included = Object.keys(Object.values(result.metafile!.outputs)[0]!.inputs).map((path) => path.replaceAll("\uFE0F", ""));
  expect(included.some((path) => path.includes("🗂catalog/🟦.ts"))).toBe(false);
  expect(included.some((path) => path.includes("🗂catalog/🧊volumes/"))).toBe(false);
});

it("keeps explicit, declared, inline and missing environment precedence and unknown errors", () => {
  const declared = { airTempC: 20 }, explicit = { airTempC: 32 }, inline = { airTempC: 5 };
  const presets = new Map(Object.entries({ declared: { environment: declared }, explicit: { environment: explicit } })) as unknown as ReadonlyMap<string, EnvironmentPreset>;
  const asset = (referenceEnvironment?: unknown) => ({ thermal: { referenceEnvironment } }) as Asset;
  expect(resolveThermalEnvironment(asset("declared"), presets, "explicit")).toBe(explicit);
  expect(resolveThermalEnvironment(asset("declared"), presets)).toBe(declared);
  expect(resolveThermalEnvironment(asset(inline), presets)).toBe(inline);
  expect(resolveThermalEnvironment(asset(), presets)).toBeUndefined();
  expect(() => resolveThermalEnvironment(asset("missing"), presets)).toThrow("unknown environment preset missing; presets: declared, explicit");
});
