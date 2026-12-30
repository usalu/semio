/** 🧭 Exercises the production A1 and named navigation parsers against their shared neutral fixture. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [findArg] = process.argv.slice(2);
assert(findArg, "Provide the XLSX Find source directory.");
const findRoot = resolve(findArg);
const repoRoot = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const dir = join(ticket, "🗑️generated", "named-goto-typecheck");
const fixture = await Bun.file(join(findRoot, "🧪️tests/🔬️unit/goto-target.json")).json();
const source = await Bun.file(join(findRoot, "selection.rs")).text();
const marker = "/// 🧭 Resolves a single A1 reference";
const offset = source.indexOf(marker);
assert(offset >= 0);
const selector = source.slice(offset).trim();
const tests = fixture.map(({ input, expected }: { input: string; expected: { kind: string; row?: number; column?: number; name?: string } }) => {
  const expr = expected.kind === "cell" ? "Some(NavigationTarget::Cell { row: " + expected.row + ", column: " + expected.column + " })"
    : expected.kind === "name" ? "Some(NavigationTarget::Name(" + JSON.stringify(expected.name) + "))"
    : "None";
  return "assert_eq!(navigation_target(" + JSON.stringify(input) + "), " + expr + ");";
}).join("\n");
assert(tests.length > 0);
const packagePath = join(findRoot, "..", "..", "🧬️schema", "💡️inferences", "🧮️array-formula", "🦀️.rs");
const includePath = JSON.stringify(packagePath);
const model = [
  "extern crate self as semio_s_artifact_stdio_xlsx_base_model;",
  "mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {",
  "pub mod vocabulary { pub const XLSX_MAX_COLUMN: u32 = 16383; pub const XLSX_MAX_ROW: u32 = 1048576; }",
  "pub mod inferences { #[path = " + includePath + "] pub mod array_formula; }",
  "} } } } }",
].join("\n");
await mkdir(dir, { recursive: true });
const modelEntry = join(dir, "root_model.rs");
const selectorEntry = join(dir, "goto_target.rs");
await Bun.write(modelEntry, model + "\n");
await Bun.write(selectorEntry, selector + "\n#[test]\nfn shared_cases() {\n" + tests + "\n}\n");
await Bun.write(join(dir, "main.rs"), 'include!("root_model.rs");\ninclude!("goto_target.rs");\n');
const rustc = join(homedir(), ".local", "bin", "rustc");
const executable = join(dir, process.platform === "win32" ? "goto_target.exe" : "goto_target");
async function run(args: string[]) {
  const child = Bun.spawn(args, { stdout: "pipe", stderr: "pipe", cwd: repoRoot });
  const [status, output, error] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  assert.equal(status, 0, error.slice(0, 3200));
  return output;
}
await run([rustc, "+nightly-2026-07-20", "--edition=2024", "--test", join(dir, "main.rs"), "-o", executable]);
const output = await run([executable]);
assert.match(output, /test shared_cases \.\.\. ok/);
console.log("Production XLSX A1 and Go To named parsers passed " + fixture.length + " shared cases.");
