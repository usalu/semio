import { expect, test } from "bun:test";
import { checkSuccessionTransport } from "./succession-law.ts";

test("authenticates active and retiring Original succession", async () => {
  expect(await checkSuccessionTransport()).toBe(8);
});
