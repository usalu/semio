import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import vectors from "./🔣️.json";
import schema from "./🧬️.json";
import { bootstrapRepoCommandV1, publicRepoCommandV1 } from "../🟦️.ts";
import { runSealedDoorV1 } from "../../../🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import stamps from "../../../🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json";

test("owned bootstrap launch binds the exact child root and preserves portable arguments", () => {
  expect(new Ajv({ strict: true }).validate(schema, vectors)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of vectors) {
      const environment = { SEMIO_WORKSPACE_ROOT: row.ambient, REPO_ROOT: row.ambient, SEMIO_SCRIPT_CAPABILITIES: "issued-envelope", MARKER: row.name };
      const [executable, args, child] = bootstrapRepoCommandV1(row.root, row.args, environment, [row.binary, ...row.prefix]);
      const oracle = db.query("SELECT json_group_array(value) AS args FROM (SELECT value FROM json_each(?1) UNION ALL SELECT value FROM json_each(?2))").get(JSON.stringify(row.prefix), JSON.stringify(row.args)) as { args: string };
      expect(executable, row.name).toBe(row.binary);
      expect(args, row.name).toEqual(JSON.parse(oracle.args));
      expect(child.SEMIO_WORKSPACE_ROOT, row.name).toBe(row.root);
      expect(child.REPO_ROOT, row.name).toBe(row.root);
      expect(child.SEMIO_SCRIPT_CAPABILITIES, row.name).toBe("issued-envelope");
      expect(environment.REPO_ROOT, row.name).toBe(row.ambient);
    }
    const root = process.cwd(), script = "process.stdout.write(JSON.stringify({cwd:process.cwd(),root:process.env.SEMIO_WORKSPACE_ROOT,repo:process.env.REPO_ROOT,args:process.argv.slice(1),envelope:process.env.SEMIO_SCRIPT_CAPABILITIES}))";
    const [executable, args, environment] = bootstrapRepoCommandV1(root, ["a b", ""], { ...process.env, SEMIO_WORKSPACE_ROOT: "/wrong", REPO_ROOT: "/parent", SEMIO_SCRIPT_CAPABILITIES: "issued-envelope" }, [process.execPath, "-e", script]);
    const child = spawnSync(executable, args, { cwd: root, env: environment, encoding: "utf8" });
    expect(child.status).toBe(0);
    expect(JSON.parse(child.stdout)).toEqual({ cwd: root, root, repo: root, args: ["a b", ""], envelope: "issued-envelope" });
  } finally { db.close(); }
});


test("real repository launcher preserves snapshot test-file flags", () => {
  const root = process.cwd();
  const entry = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts");
  const file = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🚪️command/🧪️tests/🟦️.ts";
  const [executable, args, environment] = bootstrapRepoCommandV1(root, [entry, "repo", "test-file", "--language=en", "--remote-only", "--dry-run", "--json", "--", file], { ...process.env, SEMIO_LANGUAGE: "en" });
  const child = spawnSync(executable, args, { cwd: root, env: environment, encoding: "utf8", timeout: 30000 });
  expect(child.status, child.stderr).toBe(0);
  expect(JSON.parse(child.stdout).files.map((row: { file: string }) => row.file)).toEqual([file]);
});

test("an owned bootstrap child is a command of its own and never inherits the partition pin of its parent", () => {
  const pinned = Object.fromEntries(stamps.$defs.Policy.const.replacementUnset.map(name => [name, "inherited"]));
  const [, , child] = bootstrapRepoCommandV1("/root", ["run", "a:b"], { ...pinned, MARKER: "kept", SEMIO_SCRIPT_CAPABILITIES: "issued-envelope" });
  for (const name of stamps.$defs.Policy.const.replacementUnset) expect((child as Record<string,string|undefined>)[name], name).toBeUndefined();
  expect(child.MARKER).toBe("kept");
  expect(child.SEMIO_SCRIPT_CAPABILITIES).toBe("issued-envelope");
});

test("a command of its own gets the environment without the pin, a command that continues the same one keeps it", async () => {
  const pinned = Object.fromEntries(stamps.$defs.Policy.const.replacementUnset.map(name => [name, "inherited"]));
  const [, , own] = publicRepoCommandV1("/root", ["run", "a:b"], { ...pinned, MARKER: "kept" });
  for (const name of stamps.$defs.Policy.const.replacementUnset) expect(own[name], name).toBeUndefined();
  expect(own.MARKER).toBe("kept");
  const directory = mkdtempSync(join(tmpdir(), "pin-"));
  try {
    const snapshot = join(directory, "snapshot");
    writeFileSync(snapshot, "");
    const code = await runSealedDoorV1({ launch: ["-e", "process.exit(process.env.SEMIO_SEALED_PARTITION_PIN==='pin'&&process.env.SEMIO_SEALED_PARTITION_DIGEST==='digest'?0:3)"], snapshotPath: snapshot, root: directory, environment: {}, readsGraph: false, pin: "pin", pinned: "digest", startReportMilliseconds: 50 });
    expect(code).toBe(0);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
