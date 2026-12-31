import { expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import fixture from "./raster-module-copy.json" with { type: "json" };
import { copyRasterBrowserSupportV1, copyWritableRasterModuleV1 } from "./release/module-copy.ts";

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


test("copying a retained module preserves the source and grants write access on the destination", async () => {
  const generated = resolve(import.meta.dir, "../🗑️generated");
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "r-"));
  const source = join(work, "source");
  const target = join(work, "target");
  const members = fixture.writableCopy.members.map(row => ({ ...row, original: join(source, ...row.path.split("/")), copied: join(target, ...row.path.split("/")) }));
  try {
    for (const { original, content } of members) {
      mkdirSync(dirname(original), { recursive: true });
      writeFileSync(original, content);
      chmodSync(original, 0o400);
    }
    await copyWritableRasterModuleV1(source, target);
    for (const { original, copied, content } of members) {
      expect(readFileSync(copied, "utf8")).toBe(content);
      expect(statSync(original).mode & 0o200).toBe(0);
      expect(statSync(copied).mode & 0o200).toBe(0o200);
      writeFileSync(copied, "updated");
      expect(readFileSync(original, "utf8")).toBe(content);
    }
  } finally {
    for (const { original } of members) chmodSync(original, 0o600);
    rmSync(work, { recursive: true, force: true });
  }
});
