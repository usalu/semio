import { expect, test } from "bun:test";
import * as appChannel from "./🟦️.ts";

test("the app-channel package entry loads its implemented public surface", () => {
  expect(typeof appChannel.AppChannelClient).toBe("function");
  expect(typeof appChannel.DocumentArchiveLoadHost).toBe("function");
});
