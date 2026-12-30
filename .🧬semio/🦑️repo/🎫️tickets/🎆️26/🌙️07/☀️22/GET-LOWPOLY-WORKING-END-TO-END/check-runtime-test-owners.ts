/** 🧰️ Checks the Lowpoly runtime test owner against Cargo package declarations. */
import * as assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import ts from "typescript";
import fixture from "./runtime-test-owners.json" with { type: "json" };

const source = ts.createSourceFile(fixture.runner, await Bun.file(fixture.runner).text(), ts.ScriptTarget.Latest, true);
const owner = source.statements.find((node): node is ts.ClassDeclaration => ts.isClassDeclaration(node) && node.name?.text === "RuntimeTestScript");
assert.ok(owner);
const invocation = { identity: "test-run" };
const fixtureArguments = ["--", "--list"];
let selected: string[] | undefined;
const tested = new Function("BundleScript", "resolveTestLevel", "runRepositoryCargoTests",
  ts.transpile(owner.getText(source), { target: ts.ScriptTarget.ES2022 }) + "\nreturn new RuntimeTestScript();")(
  class { repoRoot = "fixture"; invocation = invocation; },
  (rest: string[]) => ({ rest }),
  async (packages: string[], workspace: string, owner: unknown, args: string[]) => {
    assert.equal(workspace, "fixture");
    assert.equal(owner, invocation);
    assert.deepEqual(args, fixtureArguments);
    assert.equal(selected, undefined);
    selected = packages;
  },
);
await tested.run(fixtureArguments);
assert.ok(selected);
assert.equal(new Set(selected).size, selected.length);

const database = new Database(":memory:");
try {
  const missing = database.query<{ name: string }, [string, string]>(
    "SELECT expected.value AS name FROM json_each(?) AS expected EXCEPT SELECT actual.value FROM json_each(?) AS actual"
  );
  for (const owner of fixture.owners) {
    const manifest = await Bun.file(owner.manifest).text();
    assert.equal(manifest.match(/^name = "([^"]+)"/m)?.[1], owner.package);
  }
  assert.deepEqual(missing.all(JSON.stringify(fixture.owners.map(owner => owner.package)), JSON.stringify(selected)), []);
} finally {
  database.close();
}
console.log("The Lowpoly runtime target runs each component transform and authored example test owner.");
