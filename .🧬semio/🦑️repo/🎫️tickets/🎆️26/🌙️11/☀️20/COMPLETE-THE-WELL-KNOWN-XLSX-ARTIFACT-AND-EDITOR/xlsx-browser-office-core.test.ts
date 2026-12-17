import {expect, test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {verifyOfficeCore} from "./xlsx-browser-office-core.ts";

test("the observed HTTP core is bound to the exact activation bytes", async () => {
  const local = join(import.meta.dir, "activation-digest-fixture.json");
  const bytes = await readFile(local);
  expect(await verifyOfficeCore(undefined, undefined)).toBeUndefined();
  await expect(verifyOfficeCore(local, undefined)).rejects.toThrow("did not load");
  expect(await verifyOfficeCore(local, async () => bytes)).toBe("a8b9de965e335b086854a906555bdc1b2774099be03ed5b7175e5c99474c0e90");
  await expect(verifyOfficeCore(local, async () => new TextEncoder().encode("stale"))).rejects.toThrow("managed instance");
  await expect(verifyOfficeCore(local, async () => { throw new Error("Browser response unavailable"); })).rejects.toThrow("Browser response unavailable");
});
