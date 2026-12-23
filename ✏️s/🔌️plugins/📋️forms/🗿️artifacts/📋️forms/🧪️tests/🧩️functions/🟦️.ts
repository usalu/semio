/** 🧩️ Registers every exported `test…` function of the modules that register nothing themselves, so an oracle module needs no hand-written entry. */
import { test } from "bun:test";
import { join, resolve } from "node:path";
import { discoverFormsFunctions } from "../🔍️discovery/🟦️.ts";

const artifact = resolve(import.meta.dir, "../..");
for (const { path, names } of discoverFormsFunctions(artifact)) {
  const functions = (await import(join(artifact, path))) as Record<string, () => void | Promise<void>>;
  for (const name of names) test(`${path} ${name}`, () => functions[name]!(), 60_000);
}
