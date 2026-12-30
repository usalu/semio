/** 🧪️ The error summary of `typecheck-a.ts` on a made-up compiler output. */
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { errors, typeErrors } from "./typecheck-a";

test("names every file with an error once per distinct error and ignores warnings", () => {
  const log = "warning: unused\n --> a.rs:1:1\nerror[E0433]: failed to resolve\n  --> src/b.rs:3:5\nerror[E0433]: failed to resolve\n  --> src/b.rs:9:5\nerror[E0308]: mismatched types\n  --> src/b.rs:4:1\nerror: could not compile `x`\n";
  expect([...errors(log)].map(([file, heads]) => [file, [...heads]])).toEqual([["src/b.rs", ["error[E0433]: failed to resolve", "error[E0308]: mismatched types"]]]);
});

test("reports a type error of the patched tree that the other tree does not have, without its position", () => {
  const scratch = mkdtempSync(join(tmpdir(), "typecheck-a-test-"));
  const [before, after] = ["before", "after"].map((name) => join(scratch, name));
  for (const [root, value] of [[before!, "1"], [after!, "\"one\""]] as const) {
    mkdirSync(root);
    writeFileSync(join(root, "a.ts"), `import { join } from "node:path";\nexport const held: number = ${value};\nexport const path = join("a");\n`);
  }
  const modules = resolve(import.meta.dir, "../../../../../../..", "node_modules");
  const [old, now] = [before!, after!].map((root, index) => [...typeErrors(root, ["a.ts", "absent.ts"], modules, join(scratch, `config-${index}`))]);
  expect(old).toEqual([]);
  expect(now).toEqual(["a.ts error TS2322: Type 'string' is not assignable to type 'number'."]);
  rmSync(scratch, { recursive: true });
}, 60_000);
