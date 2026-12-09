import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import vectors from "./🔣️.json";
import schema from "./🧬️.json";
import { bootstrapRepoCommandV1 } from "../🟦️.ts";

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
