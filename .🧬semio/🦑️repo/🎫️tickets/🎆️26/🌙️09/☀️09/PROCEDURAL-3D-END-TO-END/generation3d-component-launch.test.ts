import { expect, test } from "bun:test";
import { generation3dPin } from "./generation3d-component-launch";

test("the fixed closure requires the canonical prototype emitter pin", () => {
  const pin = ["a", "b", "c"].map(x => x.repeat(64)).join(":");
  expect(generation3dPin(["--published-emitter", pin], "prototype", "darwin")).toMatchObject({ mode: "prototype", platform: "darwin", binarySha256: "a".repeat(64) });
  for (const [args, mode, platform] of [[[], "prototype", "darwin"], [["--published-emitter", pin, "--fresh-lane"], "prototype", "darwin"], [["--published-emitter", "bad"], "prototype", "darwin"], [["--published-emitter", pin], "release", "darwin"], [["--published-emitter", pin], "prototype", "unknown"]] as const) {
    expect(() => generation3dPin(args, mode, platform)).toThrow();
  }
});
