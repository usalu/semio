import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { qualificationChild } from "./qualification-child-environment.mjs";
import fixture from "./fixtures/qualification-child-environment.json" with {type: "json"};

for (const {name, strict, overrides, expected, flags} of fixture.cases) {
  test(name, () => {
    const child = qualificationChild(["bun", "gate.mjs", "site"], fixture.inherited, strict, overrides);
    assert.deepEqual(child.env, expected);
    assert.deepEqual(child.command, ["bun", ...flags, "gate.mjs", "site"]);
  });
}

test("production Bun children cannot reload diagnostic flags from dotenv", {skip: !process.versions.bun}, () => {
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  mkdirSync(generated, {recursive: true});
  const cwd = mkdtempSync(join(generated, "env-"));
  try {
    writeFileSync(join(cwd, ".env"), "CAD_IMPORT_VERIFY_ONLY=1\nSKIP=preview\n");
    const probe = 'console.log(JSON.stringify([process.env.CAD_IMPORT_VERIFY_ONLY, process.env.SKIP]))';
    const invoke = strict => {
      const {command: [runtime, ...args], env} = qualificationChild(
        [process.execPath, "-e", probe], {PATH: process.env.PATH}, strict, {},
      );
      return JSON.parse(execFileSync(runtime, args, {cwd, env, encoding: "utf8"}));
    };
    assert.deepEqual(invoke(false), ["1", "preview"]);
    assert.deepEqual(invoke(true), [null, null]);
  } finally {
    rmSync(cwd, {recursive: true});
  }
});
