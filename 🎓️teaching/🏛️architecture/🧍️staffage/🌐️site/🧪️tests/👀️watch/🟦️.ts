import { expect, it } from "vitest";
import { staffageDevWatchOptions } from "../../🏗️builder/🌐️vite/🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json";

for (const { platform, setting, expected } of cases) {
  it(`resolves Staffage watching for ${platform} with ${setting ?? "default"} settings`, () => {
    expect(staffageDevWatchOptions(platform, setting ?? undefined)).toEqual(expected);
  });
}
