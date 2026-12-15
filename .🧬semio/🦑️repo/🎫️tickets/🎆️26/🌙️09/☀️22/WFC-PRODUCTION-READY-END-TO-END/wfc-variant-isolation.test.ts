import { expect, test } from "bun:test";
import { runVariantIsolated } from "./wfc-variant-isolation.ts";

test("variant setup, acceptance and cleanup failures do not skip subsequent variants", async () => {
  const visited: string[] = [], failures: string[] = [], closed: string[] = [];
  let exitCode = 0;
  for (const name of ["setup", "acceptance", "cleanup", "next"]) {
    await runVariantIsolated(async () => {
      visited.push(name);
      if (name === "setup" || name === "acceptance") throw new Error(name);
    }, async () => {
      closed.push(name);
      if (name === "cleanup") throw new Error(name);
    }, error => { failures.push((error as Error).message); exitCode = 1; });
  }
  expect(visited).toEqual(["setup", "acceptance", "cleanup", "next"]);
  expect(closed).toEqual(visited);
  expect(failures).toEqual(["setup", "acceptance", "cleanup"]);
  expect(exitCode).toBe(1);
});
