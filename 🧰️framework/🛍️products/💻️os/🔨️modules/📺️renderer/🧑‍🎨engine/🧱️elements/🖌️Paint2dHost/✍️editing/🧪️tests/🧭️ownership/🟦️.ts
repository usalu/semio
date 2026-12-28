/** 🖌️ Check every owned input before starting the compiler and test runner. */
import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { access } from "node:fs/promises";
import { join } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { planEditingTests } from "../plan.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const owner = join(import.meta.dir, "../..");
const repoRoot = findWorkspaceRoot(owner);
const source = join(owner, "🟦️.ts");
const suite = join(owner, "🧪️tests/🟦️.ts");
const ownership = join(owner, "🧪️tests/🧭️ownership/🟦️.ts");

for (const row of fixture.cases) test(row.name, async () => {
  const missing = join(owner, `missing-${crypto.randomUUID()}`);
  const files = new Map([[source, row.source], [suite, row.tests], [ownership, row.ownership !== false]]);
  const resolve = (path: string) => files.get(path) ? path : missing;
  expect([...files.keys()].every(path => existsSync(resolve(path)))).toBe(row.admit);
  const plan = planEditingTests(owner, repoRoot, path => access(resolve(path)));
  if (!row.admit) return void await expect(plan).rejects.toMatchObject({ code: "ENOENT" });
  const commands = await plan;
  expect(commands).toHaveLength(2);
  expect(commands[0]!.at(-1)).toBe(source);
  expect(commands[1]).toEqual(["test", suite, ownership]);
});
