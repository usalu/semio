import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import fixture from "./raster-module-copy.json" with { type: "json" };
import { copyRasterBrowserSupportV1 } from "./release/module-copy.ts";

test("support refresh preserves the selected component and its matching receipt", async () => {
  const generated = resolve(import.meta.dir, "../🗑️generated");
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "m-"));
  const file = (root: string, name: string) => join(work, root, ...name.split("/"), "member");
  const write = (target: string, value: string) => {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, value);
  };
  try {
    for (const row of fixture.cases) {
      write(file("s", row.path), "current");
      write(file("t", row.path), "held");
    }
    await copyRasterBrowserSupportV1(join(work, "s"), join(work, "t"), fixture.selection);
    for (const row of fixture.cases) expect(readFileSync(file("t", row.path), "utf8"), row.path).toBe(row.copy ? "current" : "held");
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
