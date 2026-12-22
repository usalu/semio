/** 🥾️ Checks the fleet entry declaration against its schema and against the boot program that installs into that directory. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { posix, win32 } from "node:path";
import Ajv from "ajv";
import { entryDirectoryV1 } from "../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs";

const module = new URL("../../", import.meta.url);
const read = (relative: string): any => JSON.parse(readFileSync(new URL(relative, module), "utf8"));
const declaration = read("🥾️fleet-entry/🔣️.json"), validate = new Ajv({ strict: true }).compile(read("🥾️fleet-entry/🧬️schema/🔣️.json"));

test("the declaration satisfies its closed schema for the independent validator", () => {
  expect(validate(declaration), JSON.stringify(validate.errors)).toBe(true);
  for (const name of [".", "..", "a/b"]) {
    const copy = structuredClone(declaration);
    copy.directories.linux.path = [name];
    expect(validate(copy), name).toBe(false);
  }
});

test("the declaration names the directory of the boot program", () => {
  for (const platform of ["darwin", "linux", "win32"] as const) {
    const system = platform === "win32" ? win32 : posix, home = platform === "win32" ? "C:\\Users\\u" : "/home/u", directory = declaration.directories[platform];
    const expected = (env: Record<string, string>): string => env[declaration.environment] ?? system.join(env[directory.environment] ?? system.join(home, ...directory.fallback), ...directory.path);
    for (const env of [{}, { [declaration.environment]: system.join(home, "override") }, { XDG_DATA_HOME: system.join(home, "data") }, { LOCALAPPDATA: system.join(home, "local") }] as Record<string, string>[]) expect(entryDirectoryV1(env, platform, home), platform).toBe(expected(env));
  }
});
