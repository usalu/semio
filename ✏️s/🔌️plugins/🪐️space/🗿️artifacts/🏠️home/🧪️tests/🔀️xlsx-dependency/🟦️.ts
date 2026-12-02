import { expect, test } from "bun:test";
import { Glob } from "bun";
import { parse } from "@iarna/toml";
import fixture from "./🔣️.json";

test("Home excludes XLSX while keeping its ZIP carrier in manifests and locks", async () => {
  const root = "✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home"; const rows = new Map<string, any>();
  for await (const path of new Glob("**/Cargo.toml").scan({cwd:root,onlyFiles:true})) {
    const text = await Bun.file(root + "/" + path).text(), actual = Bun.TOML.parse(text) as any, oracle = parse(text) as any;
    expect(actual.dependencies?.[fixture.removed]).toEqual(oracle.dependencies?.[fixture.removed]);
    if (actual.package?.name) rows.set(actual.package.name, actual);
  }
  const workspace = Bun.TOML.parse(await Bun.file(root + "/Cargo.toml").text()) as any;
  expect(workspace.workspace.dependencies[fixture.removed]).toBeUndefined();
  for (const name of fixture.homePackages) { const row = rows.get(name); expect(row).toBeDefined(); expect(row.dependencies[fixture.removed]).toBeUndefined(); expect(row.dependencies[fixture.retained]).toBeDefined(); }
  for (const path of fixture.locks) { const text = await Bun.file(path).text(), lock = Bun.TOML.parse(text) as any, oracle = parse(text) as any; expect(lock.package.length).toBe(oracle.package.length); for (const name of fixture.homePackages) { const row = lock.package.find((value: any) => value.name === name); expect(row).toBeDefined(); expect(row.dependencies).not.toContain(fixture.removed); expect(row.dependencies).toContain(fixture.retained); } }
});

test("XLSX lock rows match remaining consumers", async () => {
  for (const [path, expected] of fixture.retainedXlsxByLock) { const lock = parse(await Bun.file(path as string).text()) as any; expect(lock.package.filter((row:any) => row.name.startsWith(fixture.removed)).map((row:any) => row.name).sort()).toEqual(expected); }
});
