import { expect, test } from "bun:test";
import cases from "./firefox-launch-cases.json";
import { launchRasterFirefox } from "./raster-firefox-launch.ts";

for (const fixture of cases) {
  test(`Firefox startup ${fixture.result} from ${fixture.first ?? "successful launch"}`, async () => {
    const channels: string[] = [];
    const original = fixture.first === null ? null : new Error(fixture.first);
    const stock = fixture.stock === null ? null : new Error(fixture.stock);
    const launched = launchRasterFirefox(async ({ headless, channel = "pinned" }) => {
      expect(headless).toBe(true);
      channels.push(channel);
      if (channel === "pinned" && original) throw original;
      if (channel === "moz-firefox" && stock) throw stock;
      return channel;
    });
    if (fixture.result === "original error") {
      expect(await launched.catch(failure => failure)).toBe(original);
    } else if (fixture.result === "aggregate error") {
      const failure = await launched.catch(reason => reason);
      expect(failure).toBeInstanceOf(AggregateError);
      expect(failure.errors).toEqual([original, stock]);
    } else {
      expect(await launched).toBe(fixture.result);
    }
    expect(channels).toEqual(fixture.expected);
  });
}
