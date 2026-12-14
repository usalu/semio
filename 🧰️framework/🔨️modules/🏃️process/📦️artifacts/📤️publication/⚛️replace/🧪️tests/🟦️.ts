import { expect, test } from "bun:test";
import vectors from "../🔣️.json" with { type: "json" };
import { replaceFileV1, replaceStrategyV1, type ReplaceHostV1 } from "../🟦️.ts";

/** 🧪️ A fake filesystem that records operations and refuses to delete or overwrite locked paths, like Windows does for a running executable. */
const fake = (files: readonly string[], locked: readonly string[]) => {
  const present = new Set(files), operations: string[][] = [];
  const filesystem = {
    exists: (path: string) => present.has(path),
    rename: (from: string, to: string) => { if (locked.includes(to) && present.has(to)) throw new Error("EPERM"); operations.push(["rename", from, to]); present.delete(from); present.add(to); },
    remove: (path: string) => { operations.push(["remove", path]); if (locked.includes(path)) throw new Error("EBUSY"); present.delete(path); },
    list: (directory: string) => [...present].filter(path => path.startsWith(directory + "/") && !path.slice(directory.length + 1).includes("/")).map(path => path.slice(directory.length + 1)),
    mkdir: () => undefined,
  };
  return { present, operations, filesystem };
};

test("the strategy of each platform follows the vectors", () => {
  for (const row of vectors.strategies) expect(replaceStrategyV1(row.platform), row.platform).toBe(row.strategy as never);
});

test("replacing a file behaves per platform on a fake filesystem", () => {
  for (const row of vectors.cases) {
    const world = fake(row.files, (row as { locked?: string[] }).locked ?? []);
    const host: ReplaceHostV1 = { platform: row.platform, pid: row.pid, alive: pid => (row.alive as number[]).includes(pid), filesystem: world.filesystem };
    replaceFileV1("/n/repo", "/d/repo", host);
    expect(world.operations, row.id).toEqual(row.operations);
    expect([...world.present].sort(), row.id).toEqual(row.expect);
  }
});
